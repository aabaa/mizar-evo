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
    local_source_frontend("subset", text)
}

fn local_source_frontend(module: &str, text: &str) -> SubsetSourceFixture {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let ordinal = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = scratch_from(&foundation_2026_root(), &format!("m-seq-{ordinal}"));
    let resolved = packages(&root);
    let package = resolved.first_key_value().unwrap().1;
    let path = package.root.join(format!("src/{module}.miz"));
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
                module_path: ModulePath::new(module),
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

fn resolve_local(
    output: &SubsetSourceFixture,
) -> Result<
    (
        mizar_resolve::resolved_ast::SurfaceResolvedArena,
        mizar_resolve::symbols::SymbolCollectionResult,
    ),
    String,
> {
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
    let symbols = SignatureProjectionExtractor::new(
        ast,
        &shells,
        NamespacePath::new(source.module().path().as_str()),
    )
    .collect(source.module());
    match symbols.diagnostics() {
        [] => {}
        [diagnostic] => return Err(format!("resolver.{:?}", diagnostic.class())),
        diagnostics => panic!("unexpected symbol diagnostics: {diagnostics:?}"),
    }
    Ok((source, symbols))
}

fn with_subset_sequent<T>(
    output: &SubsetSourceFixture,
    consume: impl FnOnce(
        &mizar_checker::source_sequent::SourceSequentCheck<'_>,
        &mizar_core::core_ir::CoreIr,
        &mizar_vc::vc_ir::VcSet,
    ) -> T,
) -> Result<T, String> {
    let (source, symbols) = resolve_local(output)?;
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

use mizar_driver::{export_source_sequent, source_sequent_validity_receipt as validity_receipt};

fn export_policy() -> mizar_proof::policy::VerifierPolicy {
    mizar_proof::policy::VerifierPolicy::development()
        .with_instance_search_limits(Some([4, 3, 0, 1]))
}

#[test]
fn subset_sequent_formal_export() {
    use mizar_artifact::{claim::read_claim_closure, store::parse_canonical_json_bytes};
    use mizar_checker::type_checker::FormulaKind as K;
    use mizar_kernel::sat_encoding::EncodedSatProblem;
    use mizar_proof::claim::source_claim_identity;
    let output = subset_sequent_frontend(TRANSITIVITY);
    with_subset_sequent(&output, |check, core, vcs| {
        let snapshot = vcs.snapshot();
        let witness = output.witness.as_ref().unwrap();
        let export = || export_source_sequent(&output, witness, check, snapshot).unwrap();
        let bytes = export();
        assert_eq!(bytes, export());
        let data: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(data["schema"], "source-sequent/v1");
        assert_eq!(data["observations"], json!({"seed":"Active","vc":"Open"}));
        assert_eq!(
            data["snapshot"],
            snapshot.to_published_schema_string().unwrap()
        );
        assert!(data.get("claim").is_none() && data.get("validity").is_none());
        let syntax = &data["syntax"];
        assert_eq!(syntax["original"], json!(original_source().as_bytes()));
        assert_eq!(
            syntax["tokens"].as_array().unwrap().len(),
            output.tokens.tokens.len()
        );
        let raw = |v: &Value| serde_json::from_value::<Vec<u8>>(v.clone()).unwrap();
        let ast = mizar_syntax::SurfaceAst::from_canonical_bytes(
            &raw(&syntax["ast"]),
            output.source.source_id,
        )
        .unwrap();
        assert_eq!(Some(ast), output.ast);
        let p = &data["production"];
        let (tg, digest) = mizar_resolve::resolved_ast::builtin_tg_interface().unwrap();
        assert_eq!(p["tg_interface"], tg);
        assert_eq!(p["tg_digest"], digest.to_lower_hex());
        let [row] = p["rows"].as_array().unwrap().as_slice() else {
            panic!()
        };
        let (seed_id, seed) = core.obligation_seeds().iter().next().unwrap();
        assert_eq!(row["seed"], seed_id.index());
        assert_eq!(row["handoff"], vcs.seed_accounting()[0].handoff.index());
        assert_eq!(row["vc"], vcs.vcs()[0].id.index());
        assert_eq!(row["goal"], seed.goal.unwrap().index());
        assert_eq!(row["polarity"], "assert_false_for_refutation");
        assert_eq!(row["context"].as_array().unwrap().len(), 1);
        assert_eq!(row["context"][0]["formula"], seed.context[0].index());
        assert_eq!(row["context"][0]["role"], "positive_cited_definition");
        assert_eq!(p["definition"]["formula"], check.roots().0);
        assert_eq!(p["definition"]["body"], check.definiens());
        assert_eq!(p["terms"].as_array().unwrap().len(), core.terms().len());
        for (id, range, binding) in check.terms() {
            assert_eq!(
                p["terms"][id],
                json!({"id":id, "span":[range.start,range.end], "binding":binding})
            );
        }
        assert_eq!(
            p["formulas"].as_array().unwrap().len(),
            core.formulas().len()
        );
        for (id, kind, range, children, args) in check.formulas() {
            let formula = &p["formulas"][id];
            assert_eq!(formula["span"], json!([range.start, range.end]));
            let node = &formula["node"];
            match (kind, node[0].as_str().unwrap()) {
                (K::Quantified, "forall") => {
                    assert_eq!(node[2], children[0]);
                    let guards = node[1].as_array().unwrap();
                    assert_eq!(guards.len(), args.len());
                    for (pair, var) in guards.iter().zip(args) {
                        assert_eq!(pair[0], *var);
                        let guard = &p["formulas"][pair[1].as_u64().unwrap() as usize]["node"];
                        assert_eq!(guard[0], "guard");
                        assert_eq!(guard[1], p["bindings"][*var]["type"]);
                        assert_eq!(
                            p["terms"][guard[2].as_u64().unwrap() as usize]["binding"],
                            *var
                        );
                    }
                }
                (K::TypeAssertion, "guard") => assert_eq!(node[2], args[0]),
                (K::PredicateApplication, "atom") => assert_eq!(
                    node,
                    &json!(["atom", source_claim_identity(check.symbols().0), args])
                ),
                (K::Membership, "in") => assert_eq!(
                    node,
                    &json!(["in", check.membership().as_str(), args[0], args[1]])
                ),
                (K::Conjunction, "and") => assert_eq!(node[1], json!(children)),
                (K::Biconditional, "iff") | (K::Implication, "implies") => {
                    assert_eq!(json!([node[1], node[2]]), json!(children))
                }
                _ => panic!("unexpected FOL node {node}"),
            }
        }
        let problem =
            translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
        let encoded = mizar_atp::backend::EncodedBackendProblem::encode(
            &problem,
            mizar_atp::problem::ConcreteFormat::Tptp,
        )
        .unwrap();
        let translation = &row["translation"];
        assert_eq!(raw(&translation["fof"]), encoded.input_text());
        assert_eq!(translation["symbols"], json!(encoded.symbol_bindings()));
        assert_eq!(translation["labels"], json!(encoded.formula_labels()));
        let policy = export_policy();
        let receipt =
            |stored| validity_receipt(&output, witness, check, snapshot, &policy, &bytes, stored);
        let first = receipt(None).unwrap();
        assert_eq!(receipt(Some(&first)).unwrap(), first);
        let valid: Value = serde_json::from_slice(&first).unwrap();
        assert_eq!(valid["target"], row["target"]);
        let mut hash = mizar_session::domain_hasher("mizar-driver/source-sequent/v1");
        hash.update(&bytes);
        assert_eq!(valid["export"], hash.finalize().to_hex().as_str());
        let replay = EncodedSatProblem::from_source_sequent(
            check,
            &vcs.debug_text(),
            &raw(&valid["candidate"]),
        )
        .unwrap();
        assert_eq!(raw(&valid["sat_problem"]), replay.canonical_bytes());
        let artifact = parse_canonical_json_bytes(&raw(&valid["claim"]), "export").unwrap();
        let closure = read_claim_closure(&artifact).unwrap();
        assert_eq!(closure.source_hash, output.source.source_hash);
        assert_eq!(
            closure.policy_fingerprint,
            policy.policy_fingerprint().hash()
        );
        assert!(!closure.proof_evidence);
        assert_eq!(closure.decisions[0].disposition, "development");
        let target = source_claim_identity(check.symbols().1);
        assert_eq!(row["theorem"], target);
        let theorem = closure
            .records
            .iter()
            .find(|r| r.identity == target)
            .unwrap();
        assert_eq!(theorem.authority, "solver_trusted_batsat");
        assert!(theorem.evidence_target.as_ref().unwrap().contains(&format!(
            "input={} provenance={}",
            encoded.input_hash().to_lower_hex(),
            encoded.provenance_hash().to_lower_hex()
        )));
        for (name, entry) in [
            (target, row),
            (source_claim_identity(check.symbols().0), &p["definition"]),
        ] {
            let record = closure.records.iter().find(|r| r.identity == name).unwrap();
            assert_eq!(entry["prerequisites"], json!(record.dependencies));
        }
        println!("production export {}", std::str::from_utf8(&bytes).unwrap());
        println!("validity receipt {}", std::str::from_utf8(&first).unwrap());
    })
    .unwrap();
}

#[test]
fn subset_sequent_formal_export_refuses_changed_inventory_before_search() {
    let output = subset_sequent_frontend(TRANSITIVITY);
    with_subset_sequent(&output, |check, _, vcs| {
        let snapshot = vcs.snapshot();
        let witness = output.witness.as_ref().unwrap();
        let bytes = export_source_sequent(&output, witness, check, snapshot).unwrap();
        let policy = export_policy();
        let refuse = |data: &Value, snapshot| {
            let wire = serde_json::to_vec(data).unwrap();
            assert_eq!(
                validity_receipt(&output, witness, check, snapshot, &policy, &wire, None)
                    .unwrap_err(),
                "source-sequent.export.inventory_mismatch"
            );
        };
        let data: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(serde_json::to_vec(&data).unwrap(), bytes);
        let p = &data["production"];
        let original = &p["rows"][0];
        let (definition, goal) = check.roots();
        let mut first = original.clone();
        first["goal"] = json!(definition);
        first["context"] = json!([]);
        let mut second = original.clone();
        second["vc"] = json!(1);
        for rows in [
            json!([]),
            json!([original, original]),
            json!([first, second]),
        ] {
            let mut changed = data.clone();
            changed["production"]["rows"] = rows;
            refuse(&changed, snapshot);
        }
        // Merge the prerequisite and theorem into one conjunction, preserving the row count.
        let mut merged = data.clone();
        let formulas = merged["production"]["formulas"].as_array_mut().unwrap();
        let id = formulas.len();
        formulas.push(json!({"id":id, "span":original["span"], "node":["and",[definition,goal]]}));
        merged["production"]["rows"][0]["goal"] = json!(id);
        refuse(&merged, snapshot);
        for (path, replacement) in [
            ("/schema", json!("source-sequent/v0")),
            ("/syntax/ast/0", json!(0)),
            ("/production/terms/0/binding", json!(0)),
            ("/production/definition/prerequisites", json!([])),
            ("/production/rows/0/seed", json!(1)),
            ("/production/rows/0/context", json!([])),
            ("/production/rows/0/prerequisites", json!([])),
            ("/production/rows/0/polarity", json!("positive")),
            ("/production/rows/0/translation/fof/0", json!(0)),
        ] {
            let mut changed = data.clone();
            let slot = changed.pointer_mut(path).unwrap();
            assert_ne!(*slot, replacement);
            *slot = replacement;
            refuse(&changed, snapshot);
        }
        let mut changed = data.clone();
        changed["production"]["formulas"][goal]["node"][1][0][1] = json!(definition);
        assert_ne!(changed, data);
        refuse(&changed, snapshot);
        let foreign = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "74".repeat(32)
        ))
        .unwrap();
        refuse(&data, foreign);
        let strict = policy.with_require_kernel_certificates(true);
        assert_eq!(
            validity_receipt(&output, witness, check, snapshot, &strict, &bytes, None).unwrap_err(),
            "source sequent requires an exact development policy"
        );
    })
    .unwrap();
}

#[test]
fn subset_sequent_formal_export_rebinds_syntax_and_receipts() {
    let output = subset_sequent_frontend(TRANSITIVITY);
    let policy = export_policy();
    let original = with_subset_sequent(&output, |check, _, vcs| {
        let snapshot = vcs.snapshot();
        let witness = output.witness.as_ref().unwrap();
        let bytes = export_source_sequent(&output, witness, check, snapshot).unwrap();
        validity_receipt(&output, witness, check, snapshot, &policy, &bytes, None).unwrap()
    })
    .unwrap();
    let text = format!(
        "\u{feff}:: layout\r\n{}",
        original_source().replace('Z', "Last").replace('\n', "\r\n")
    );
    let changed = subset_sequent_source_frontend(&text);
    with_subset_sequent(&changed, |check, _, vcs| {
        let snapshot = vcs.snapshot();
        let witness = changed.witness.as_ref().unwrap();
        let export = || export_source_sequent(&changed, witness, check, snapshot);
        let bytes = export().unwrap();
        let data: Value = serde_json::from_slice(&bytes).unwrap();
        let syntax = &data["syntax"];
        assert_eq!(syntax["original"], json!(text.as_bytes()));
        assert_ne!(text, changed.source.source_text.as_ref());
        assert!(changed.source.loading_map.is_some());
        assert_eq!(
            syntax["source_unit"],
            json!(changed.source.canonical_disk_bytes().unwrap())
        );
        assert_eq!(
            syntax["preprocessing"],
            json!(changed.preprocessed.canonical_bytes().unwrap())
        );
        assert_eq!(data["production"]["bindings"][5]["name"], "Last");
        let receipt =
            |stored| validity_receipt(&changed, witness, check, snapshot, &policy, &bytes, stored);
        let fresh = receipt(None).unwrap();
        assert_eq!(
            receipt(Some(&original)).unwrap_err(),
            "source-sequent.export.validity_mismatch"
        );
        let mut altered: Value = serde_json::from_slice(&fresh).unwrap();
        altered["candidate"][0] = json!(0);
        let tampered = serde_json::to_vec(&altered).unwrap();
        assert_eq!(
            receipt(Some(&tampered)).unwrap_err(),
            "source-sequent.export.validity_mismatch"
        );
        assert_eq!(
            export_source_sequent(&output, output.witness.as_ref().unwrap(), check, snapshot)
                .unwrap_err(),
            "source-sequent.export.foreign_source"
        );
        fs::write(
            &changed.source.file_path,
            changed.source.source_text.as_bytes(),
        )
        .unwrap();
        assert_eq!(export().unwrap_err(), "stale or foreign source context");
    })
    .unwrap();
}

#[test]
fn subset_sequent_formal_export_preserves_nonproof() {
    let output = subset_sequent_frontend(&TRANSITIVITY.replace(" & Y c= Z", ""));
    with_subset_sequent(&output, |check, core, vcs| {
        let snapshot = vcs.snapshot();
        let witness = output.witness.as_ref().unwrap();
        let bytes = export_source_sequent(&output, witness, check, snapshot).unwrap();
        let data: Value = serde_json::from_slice(&bytes).unwrap();
        let p = &data["production"];
        assert_eq!(p["bindings"].as_array().unwrap().len(), 6);
        assert_eq!(p["rows"][0]["context"][0]["formula"], check.roots().0);
        let problem =
            translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
        let encoded = mizar_atp::backend::EncodedBackendProblem::encode(
            &problem,
            mizar_atp::problem::ConcreteFormat::Tptp,
        )
        .unwrap();
        assert_eq!(
            p["rows"][0]["translation"]["fof"],
            json!(encoded.input_text())
        );
        let policy = export_policy();
        assert_eq!(
            validity_receipt(&output, witness, check, snapshot, &policy, &bytes, None).unwrap_err(),
            "no guarded Vampire candidate for source sequent"
        );
    })
    .unwrap();
}

use mizar_proof::{policy::VerifierPolicy, status::check_source_definitions};

fn admit(text: &str) -> Result<Vec<mizar_resolve::resolved_ast::SymbolId>, String> {
    let output = local_source_frontend("relations", text);
    assert!(
        output.diagnostics.is_empty(),
        "{:?} {text}",
        output.diagnostics
    );
    let (source, symbols) = resolve_local(&output)?;
    check_source_definitions(&source, symbols.env(), &VerifierPolicy::development())
}

fn relations() -> String {
    fs::read_to_string(relation_root().join("foundation/src/relations.miz")).unwrap()
}

const INTERSECTION: &str = "theorem IntersectionClient: for X, Y being set holds for z being object st z in set_intersection(X,Y) holds z in X by SetIntersectionDef;";
const APPLICATION: &str = "theorem ApplicationClient: for f being FunctionGraph holds for a being object st a in graph_domain(f) holds ordered_pair(a,graph_value(f,a)) in f by GraphValueDef;";

#[test]
fn definition_relation_clients() {
    assert!(relation_snapshot_matches_pin(&relation_root()));
    let text = format!("{}\n{INTERSECTION}\n{APPLICATION}", relations());
    let result = admit(&text).unwrap();
    assert_eq!(result.len(), 25);
    let relabeled = text
        .replace("GraphValueDef", "AtDef")
        .replace("graph_value", "apply_graph")
        .replace(
            "a being object st a in graph_domain(f) holds ordered_pair(a,apply_graph(f,a))",
            "x being object st x in graph_domain(f)\n holds ordered_pair(x,apply_graph(f,x))",
        );
    assert_eq!(admit(&relabeled).unwrap().len(), result.len());
}

#[test]
fn definition_empty_enumeration_membership() {
    let literal = "theorem NoMember: for x being object holds not x in {};";
    assert_eq!(admit(literal).unwrap().len(), 1);
    let named = "definition func ZeroDef: zero_value -> set equals {}; end;
        theorem Empty: for x being object holds not x in zero_value by ZeroDef;";
    assert_eq!(admit(named).unwrap().len(), 2);
    for invalid in [
        literal.replace("not ", ""),
        literal.replace("{}", "{x}"),
        named.replace(" by ZeroDef", ""),
        named.replace("{}", "{{}}").replace("not x", "not {}"),
    ] {
        assert_eq!(admit(&invalid).unwrap_err(), "kernel.theorem.unproved");
    }
}

#[test]
fn definition_row_witnesses_projection() {
    let source = relations();
    let covered = "theorem RangeWitness:
        for R, i, x being set st ordered_pair(i, x) in R holds
          ex a being object st a = i & ordered_pair(a, x) in R;
        theorem Covered: for R being set holds
          (for i, x being set st ordered_pair(i, x) in R holds x in graph_range(R))
          by RangeWitness, GraphRangeDef;";
    let text = format!("{source}\n{covered}");
    let output = local_source_frontend("relations", &text);
    let (arena, symbols) = resolve_local(&output).unwrap();
    let replay = || check_source_definitions(&arena, symbols.env(), &VerifierPolicy::development());
    let result = replay().unwrap();
    assert_eq!(result.len(), 25);
    assert_eq!(replay().unwrap(), result);
    let projection = "theorem Row: for R, S, i, x being set st ordered_pair(i, x) in R
        holds x in graph_range(R) by GraphRangeDef;";
    let check = |goal: &str| admit(&format!("{source}\n{goal}"));
    let listed = "theorem Row: for R,i,x being set st ordered_pair(i,x) in {ordered_pair(i,x)}
        holds ex a being object st ordered_pair(a,x) in {ordered_pair(i,x)};";
    assert_eq!(check(listed).unwrap().len(), 24);
    assert_eq!(check(projection).unwrap().len(), 24);
    assert_eq!(
        check(&projection.replace("(i, x)", "({}, x)"))
            .unwrap()
            .len(),
        24
    );
    let domain = projection
        .replace("x in graph_range", "i in graph_domain")
        .replace("GraphRangeDef", "GraphDomainDef");
    assert_eq!(check(&domain).unwrap().len(), 24);
    let cut = "theorem RangeCut:
        for R, m being set holds ex P being set st
          P = set_intersection(R, cartesian_product(m, graph_range(R))) &
          (for p being object st p in P holds p in R) &
          (for i, x being set holds (ordered_pair(i, x) in P iff ordered_pair(i, x) in R & i in m))
        by GraphRangeDef, SetIntersectionDef, CartesianProductDef, OrderedPairDef, UnorderedPairDef;";
    assert_eq!(check(cut).unwrap().len(), 24);
    assert_eq!(
        admit(
            &text
                .replace("graph_range", "image_of")
                .replace("ordered_pair", "cell")
        )
        .unwrap()
        .len(),
        25
    );
    for invalid in [
        listed.replace("ordered_pair(a,x)", "ordered_pair(a,i)"),
        listed.replace("in {ordered_pair(i,x)};", "in R;"),
        covered.replace(", GraphRangeDef", ""),
        projection.replace("x in graph_range", "i in graph_range"),
        projection.replace("graph_range(R)", "graph_range(S)"),
        projection.replace("st ordered_pair(i, x) in R", ""),
        projection.replace(
            "x in graph_range(R) by GraphRangeDef",
            "ex a being RelationGraph st ordered_pair(a, x) in R",
        ),
        cut.replace("ordered_pair(i, x) in R & ", ""),
    ] {
        assert_eq!(check(&invalid).unwrap_err(), "kernel.theorem.unproved");
    }
}

#[test]
fn definition_refinement_requires_a_strict_unique_prior_root() {
    // The primitive refinement names its root explicitly. The later local
    // refinement narrows the first operand of a unique earlier relation.
    admit(
        "definition let A, B be set; redefine pred OnSets: A core.in B means A core.in B; coherence with TGMembership; end;\n\
         definition let A be object; let B be set; pred Before: A relates B means A in B; end;\n\
         definition let A, B be set; redefine pred After: A relates B means A in B; coherence with Before; end;",
    )
    .unwrap();

    let primitive = "definition let A, B be set; redefine pred OnSets: A core.in B means A core.in B; coherence; end;";
    admit(primitive).unwrap();
    let restricted = "definition let a be object; let B be set; assume a in B; pred Inside: a inside_rel B means a in B; end;";
    let refined = "definition let A,B be set; redefine pred Restricted: A inside_rel B means A in B; coherence; end;";
    assert_eq!(
        admit(&format!("{restricted} {refined}")).unwrap_err(),
        "kernel.definition.application_guard"
    );
    admit(&format!(
        "{restricted} {}",
        refined.replace("redefine", "assume A in B; redefine")
    ))
    .unwrap();
    for (key, text) in [
        (
            "checker.definition.hidden_qualifier",
            "definition let core,B be set; redefine pred Hidden: core core.in B means core in B; coherence; end;",
        ),
        (
            "checker.refinement.target",
            "definition let A,B be set; redefine pred Own: A core.in B means A in B; coherence with Own; end;",
        ),
        (
            "checker.refinement.target",
            "definition let A, B be set; redefine pred BadTarget: A core.in B means A core.in B; coherence with SetUnionDef; end;",
        ),
        (
            "checker.refinement.not_strict",
            "definition let A, B be set; pred WideRoot: A wide_rel B means A in B; end; definition let A, B be set; redefine pred WeakRefine: A wide_rel B means A in B; coherence; end;",
        ),
        (
            "checker.refinement.ambiguous",
            "definition let A be object; let B be set; pred LeftRoot: A joined_rel B means A in B; end; definition let A be set; let B be object; pred RightRoot: A joined_rel B means B in A; end; definition let A, B be set; redefine pred AmbiguousRefine: A joined_rel B means A in B; coherence; end;",
        ),
        (
            "kernel.refinement.coherence",
            "definition let A, B be set; redefine pred FalseRefine: A core.in B means A = B; coherence with TGMembership; end;",
        ),
    ] {
        assert_eq!(admit(text).unwrap_err(), key, "{text}");
    }
}

#[test]
fn definition_unary_predicate_preserves_quantified_members() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{All, Eq, Exists, Implies, Member, True, Var},
        DefinitionRole,
    };

    let members = "definition
        let A be set;
        pred FolSetMembersDef: fol_set_members(A) means
            for x being object st x in A holds ex y being set st x = y;
        end;";
    let output = local_source_frontend("syntax", members);
    let (source, symbols) = resolve_local(&output).unwrap();
    let env = symbols.env();
    let sequence = source_sequent::check_source_definitions(&source, env).unwrap();
    let [item] = sequence.items() else {
        panic!("expected one definition")
    };
    assert_eq!(&item.symbol, env.symbols().iter().next().unwrap().symbol());
    assert_eq!(item.kind, DefinitionRole::Predicate);
    assert_eq!(item.parameters, [True]);
    let [(True, All(x, body))] = item.cases.as_slice() else {
        panic!("expected universal definition")
    };
    let Implies(guard, consequent) = body.as_ref() else {
        panic!("expected membership guard")
    };
    let Exists(y, equality) = consequent.as_ref() else {
        panic!("expected existential consequent")
    };
    assert!(x != y && *x != 0 && *y != 0);
    assert_eq!(**guard, Member(Var(*x).into(), Var(0).into()));
    assert_eq!(**equality, Eq(Var(*x).into(), Var(*y).into()));
    let policy = VerifierPolicy::development();
    for _ in 0..2 {
        assert_eq!(
            check_source_definitions(&source, env, &policy).unwrap(),
            std::slice::from_ref(&item.symbol)
        );
    }
    let claim = format!("{members} theorem Members: for A being set holds");
    admit(&format!("{claim} fol_set_members(A) by FolSetMembersDef;")).unwrap();
    for bad in [
        "fol_set_members(A);",
        "not fol_set_members(A) by FolSetMembersDef;",
    ] {
        assert_eq!(
            admit(&format!("{claim} {bad}")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
}

#[test]
fn definition_unary_predicate_checks_actuals_and_guards() {
    let blank = "definition let x be object; pred Blank: is_blank(x) means x = {}; end;
        theorem Client: for A,B being set holds";
    for call in ["is_blank B", "is_blank(B)"] {
        admit(&format!("{blank} {call} iff B = {{}} by Blank;")).unwrap();
        assert_eq!(
            admit(&format!("{blank} {call} iff A = {{}} by Blank;")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }

    let prior = "definition let A be set; assume A <> {};
        pred Outer: active_set(A) means A = A; end;";
    let client = "pred Inner: in_scope(X) means active_set(X); end;";
    admit(&format!(
        "{prior} definition let X be set; assume X <> {{}}; {client}"
    ))
    .unwrap();
    for (bindings, reason) in [
        ("let X be set;", "kernel.definition.application_guard"),
        ("let X be object;", "checker.definition.operand_type"),
    ] {
        assert_eq!(
            admit(&format!("{prior} definition {bindings} {client}")).unwrap_err(),
            reason
        );
    }
    // Until completion (EN 9.1), a fresh self-call has inline syntax.
    let text = format!("definition let X be set; {client}");
    assert_eq!(
        admit(&text.replace("active_set", "in_scope")).unwrap_err(),
        CHECKER_REFUSAL
    );
    // An active binary spelling supplies no unary root.
    let binary = "definition let A,B be set; pred Base: A active_set B means A = B; end;";
    assert_eq!(
        admit(&format!("{binary} {text}")).unwrap_err(),
        "checker.definition.unknown"
    );
    let pair = "definition let A,B be set; pred PairTest: pair_test(A,B) means A = B; end;";
    admit(pair).unwrap();
    for pattern in ["pair_test(A)", "pair_test(B,A)"] {
        assert_eq!(
            admit(&pair.replace("pair_test(A,B)", pattern)).unwrap_err(),
            "checker.definition.loci"
        );
    }
    assert_eq!(
        admit(&pair.replace("A = B", "pair_test(A,B)")).unwrap_err(),
        CHECKER_REFUSAL
    );
}

#[test]
fn definition_structure_checks_signature() {
    use mizar_checker::{
        source_sequent::{self, DefinitionRole},
        source_structure_semantics::{SourceStructureSemanticsChecker, SourceStructureType},
    };
    use mizar_core::{core_ir::ObligationSeedKind, elaborator::SourceStructureCoreNormalizer};
    use mizar_kernel::checker::check_finite_structure;

    let text = "definition
  struct FolSignature where
    field functions -> set;
    field predicates -> set;
    field function_arities -> set;
    field predicate_arities -> set;
  end;
end;";
    let output = local_source_frontend("syntax", text);
    let (source, symbols) = resolve_local(&output).unwrap();
    let env = symbols.env();
    assert_eq!(env.symbols().len(), 5);
    let sequence = source_sequent::check_source_definitions(&source, env).unwrap();
    let [item] = sequence.items() else {
        panic!("one structure")
    };
    assert_eq!(item.kind, DefinitionRole::Structure);
    let checked = sequence.structure(&item.symbol).unwrap();
    let direct =
        SourceStructureSemanticsChecker::check_source(output.ast.as_ref().unwrap(), env).unwrap();
    assert_eq!(checked.structures(), direct.structures());
    let [structure] = checked.structures() else {
        panic!("one structure")
    };
    assert_eq!(structure.symbol(), &item.symbol);
    assert_eq!(structure.spelling(), "FolSignature");
    let core = SourceStructureCoreNormalizer::lower_declaration(&sequence, &item.symbol).unwrap();
    let result = check_finite_structure(&core).unwrap();
    assert_eq!(result.goals().len(), 10);
    let domain = core.obligation_seeds().iter().next().unwrap().1.context[0];
    let CoreFormulaKind::And(guards) = &core.formulas().get(domain).unwrap().kind else {
        panic!("tuple domain")
    };
    assert_eq!(guards.len(), 4);
    let mut goals = core.obligation_seeds().iter().map(|(_, seed)| {
        assert_eq!(seed.kind, ObligationSeedKind::DefinitionCorrectness);
        assert_eq!(seed.context, [domain]);
        seed.goal.unwrap()
    });
    let CoreFormulaKind::Atom { predicate, args } =
        &core.formulas().get(goals.next().unwrap()).unwrap().kind
    else {
        panic!("aggregate guard")
    };
    assert_eq!(predicate, &item.symbol);
    let [record] = args.as_slice() else {
        panic!("one aggregate")
    };
    let mut variables = std::collections::BTreeSet::new();
    let mut changed = subset_core_parts(&core);
    for (i, name) in [
        "functions",
        "predicates",
        "function_arities",
        "predicate_arities",
    ]
    .iter()
    .enumerate()
    {
        let member = &structure.members()[i];
        assert_eq!(member.spelling(), *name);
        assert_eq!(member.ty(), &SourceStructureType::Set);
        let goal = goals.next().unwrap();
        let CoreFormulaKind::Equals { left, right } = core.formulas().get(goal).unwrap().kind
        else {
            panic!("projection equation")
        };
        assert_eq!(
            core.terms().get(left).unwrap().kind,
            CoreTermKind::Select {
                selector: member.symbol().clone(),
                base: *record,
            }
        );
        let CoreTermKind::Var(var) = core.terms().get(right).unwrap().kind else {
            panic!("field input")
        };
        assert!(variables.insert(var));
        assert!(matches!(&core.formulas().get(guards[i]).unwrap().kind,
            CoreFormulaKind::TypePred { subject, ty } if *subject == right && ty.as_str() == "set"));
        if i == 0 {
            changed.terms.get_mut(left).unwrap().kind = CoreTermKind::Select {
                selector: structure.members()[1].symbol().clone(),
                base: *record,
            };
        }
    }
    assert!(check_finite_structure(&CoreIr::try_new(changed).unwrap()).is_none());

    let mut extra = core.obligation_seeds().iter().skip(5);
    let (_, witness) = extra.next().unwrap();
    assert_eq!(witness.kind, ObligationSeedKind::DefinitionCorrectness);
    assert!(witness.context.is_empty());
    let CoreFormulaKind::Atom { predicate, args } =
        &core.formulas().get(witness.goal.unwrap()).unwrap().kind
    else {
        panic!("closed witness guard")
    };
    assert_eq!(predicate, &item.symbol);
    let [aggregate] = args.as_slice() else {
        panic!("one witness")
    };
    assert!(
        matches!(&core.terms().get(*aggregate).unwrap().kind, CoreTermKind::SetEnum(pairs) if pairs.len() == 4)
    );
    let mut empty = subset_core_parts(&core);
    empty.terms.get_mut(*aggregate).unwrap().kind = CoreTermKind::SetEnum(vec![]);
    assert!(check_finite_structure(&CoreIr::try_new(empty).unwrap()).is_none());

    for member in structure.members() {
        let (id, seed) = extra.next().unwrap();
        assert_eq!(seed.kind, ObligationSeedKind::DefinitionCorrectness);
        let [guard] = seed.context.as_slice() else {
            panic!("receiver guard")
        };
        let CoreFormulaKind::Atom { predicate, args } = &core.formulas().get(*guard).unwrap().kind
        else {
            panic!("structure guard")
        };
        assert_eq!(predicate, &item.symbol);
        let [base] = args.as_slice() else {
            panic!("one receiver")
        };
        assert!(
            matches!(core.terms().get(*base).unwrap().kind, CoreTermKind::Var(v) if !variables.contains(&v))
        );
        let CoreFormulaKind::TypePred { subject, ty } =
            &core.formulas().get(seed.goal.unwrap()).unwrap().kind
        else {
            panic!("selector result guard")
        };
        assert_eq!(ty.as_str(), "set");
        assert_eq!(
            core.terms().get(*subject).unwrap().kind,
            CoreTermKind::Select {
                selector: member.symbol().clone(),
                base: *base
            }
        );
        for context in [vec![], vec![witness.goal.unwrap()]] {
            let mut changed = subset_core_parts(&core);
            changed.obligation_seeds.get_mut(id).unwrap().context = context;
            assert!(check_finite_structure(&CoreIr::try_new(changed).unwrap()).is_none());
        }
    }
    let policy = VerifierPolicy::development();
    for _ in 0..2 {
        assert_eq!(
            check_source_definitions(&source, env, &policy).unwrap(),
            std::slice::from_ref(&item.symbol)
        );
    }
    let other = local_source_frontend("syntax", &text.replace("FolSignature", "NewSignature"));
    let (renamed, _) = resolve_local(&other).unwrap();
    assert_eq!(
        check_source_definitions(&renamed, env, &policy).unwrap_err(),
        "checker.definition.source"
    );
    assert_eq!(
        check_source_definitions(&source, env, &policy.with_checker_schema_version(2)).unwrap_err(),
        "proof.definition.policy"
    );
}

#[test]
fn definition_structure_keeps_source_order_and_citations() {
    let before = "definition func ZeroDef: zero -> set equals {}; end;";
    let after = "definition func OneDef: one -> set equals {zero}; end;";
    let claim = "theorem Client: one = {zero} by OneDef;";
    let first =
        "definition struct Graph where field edges -> set; field vertices -> set; end; end;";
    let second = "definition struct Point where field x -> set; end; end;";
    for record in [
        first,
        "definition struct Network where
        field vertices -> set;
        field edges -> set;
    end; end;",
    ] {
        let text = format!("{before} {record} {after} {second}");
        assert_eq!(admit(&format!("{text} {claim}")).unwrap().len(), 5);
        assert_eq!(
            admit(&format!(
                "{text} theorem Client: one = {{zero}} by UnknownDef;"
            ))
            .unwrap_err(),
            "checker.definition.citation"
        );
        assert_eq!(
            admit(&format!(
                "{text} theorem Client: one = {{zero}} by ZeroDef;"
            ))
            .unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
    assert_eq!(
        admit(&format!(
            "{first} definition func Bad: self_ref -> set equals self_ref; end;"
        ))
        .unwrap_err(),
        "checker.definition.circular"
    );
}

#[test]
fn definition_structure_refuses_unchecked_shapes_and_uses() {
    let plain = "struct Box where field data -> set; end;";
    let block = format!("definition {plain} end;");
    assert_eq!(
        admit("definition struct DupBox where field data -> set; field data -> set; end; end;")
            .unwrap_err(),
        "resolver.DuplicateDeclaration"
    );
    for body in [
        format!("{plain} struct Other where field x -> set; end;"),
        format!("let A be set; {plain}"),
        format!("assume {{}} = {{}}; {plain}"),
        format!("{plain} inherit Box extends set where field data from it; end;"),
        plain.replace("set", "object"),
        plain.replace("Box", "Box[X]"),
        plain.replace("set", "set := {}"),
        plain.replace("set", "Box"),
        plain.replace("field", "property"),
    ] {
        assert_eq!(
            admit(&format!("definition {body} end;")).unwrap_err(),
            CHECKER_REFUSAL,
            "{body}"
        );
    }
    assert_eq!(
        admit(&format!("{block} {block}")).unwrap_err(),
        "resolver.DuplicateDeclaration"
    );
    // EN §3.7.3. A universal type guard needs no independent witness.
    admit(&format!(
        "{block} theorem Bad: for x being Box holds x = x;"
    ))
    .unwrap();
    for use_site in [
        "theorem Bad: for x being Box holds x.missing = x;",
        "definition func Bad: bad -> set equals Box; end;",
    ] {
        assert_eq!(
            admit(&format!("{block} {use_site}")).unwrap_err(),
            "checker.definition.unknown",
            "{use_site}"
        );
    }
}

#[test]
fn definition_structure_indexed_declaration_stops_before_constructor_use() {
    let plain = "definition struct Entry where field item -> set; end; end;";
    admit(plain).unwrap();
    let indexed = "definition let i be set; let j be set;
        struct Entry[i,j] where field item -> set; end; end;";
    let output = local_source_frontend("relations", indexed);
    assert!(output.diagnostics.is_empty());
    let (source, symbols) = resolve_local(&output).unwrap();
    // EN §§5.6, 18.5. The enclosing set bindings determine the declaration.
    let policy = VerifierPolicy::development();
    let admitted = check_source_definitions(&source, symbols.env(), &policy).unwrap();
    assert_eq!(admitted.len(), 1);
    assert_eq!(
        check_source_definitions(&source, symbols.env(), &policy).unwrap(),
        admitted
    );

    for marker in ["public", "private"] {
        let marked = indexed.replace("struct", &format!("{marker} struct"));
        assert_eq!(admit(&marked).unwrap().len(), 1);
        for bad in ["j,i", "i", "i,k"] {
            assert_eq!(
                admit(&marked.replace("i,j", bad)).unwrap_err(),
                CHECKER_REFUSAL
            );
        }
    }

    // Local declarations keep separate scopes even with the same let names.
    let other = indexed.replace("Entry", "Cell'").replace("item", "value'");
    let text = format!("{indexed} {other} {}", plain.replace("Entry", "Unit'"));
    assert_eq!(admit(&text).unwrap().len(), 3);
}

#[test]
fn definition_structure_indexed_refuses_incomplete_interfaces_and_uses() {
    use mizar_frontend::{lexing::LexingDiagnosticKind, orchestration::DiagnosticCode};
    use mizar_lexer::ScopeSkeletonDiagnosticCode;

    let declaration = "definition let i be set; let j be set;
        struct Entry[i,j] where field item -> set; end; end;";
    let duplicate = local_source_frontend("relations", &declaration.replace("let j", "let i"));
    assert_eq!(duplicate.diagnostics.len(), 1);
    assert_eq!(
        duplicate.diagnostics[0].code,
        DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
            ScopeSkeletonDiagnosticCode::DuplicateBindingName
        ))
    );
    let with_use = |claim: &str| format!("{declaration} theorem Use: {claim};");
    // EN §§5.5–8, 14.4, 18.5. Exposed indices are required at both uses.
    for text in [
        with_use("for a,b being set holds for x being Entry[a,b] holds x = x"),
        with_use("for a,b being set holds Entry[a,b](item:a).item = a"),
    ] {
        let output = local_source_frontend("relations", &text);
        assert!(
            output.diagnostics.is_empty(),
            "{text} {:?}",
            output.diagnostics
        );
        let (source, symbols) = resolve_local(&output).unwrap();
        assert_eq!(
            check_source_definitions(&source, symbols.env(), &VerifierPolicy::development())
                .unwrap()
                .len(),
            2
        );
    }
    for text in [
        declaration.replace("i,j", "i,k"),
        declaration.replace("i,j", "i,i"),
        declaration.replace("i,j", "i"),
        declaration.replace("i,j", "j,i"),
        declaration.replace("j be set", "j be object"),
        declaration.replace("-> set", "-> object"),
        declaration.replace("struct", "assume i = j; struct"),
        with_use("for x being Entry holds x = x"),
        with_use("for a being set holds Entry(item:a).item = a"),
    ] {
        let output = local_source_frontend("relations", &text);
        assert!(
            output.diagnostics.is_empty(),
            "{text} {:?}",
            output.diagnostics
        );
        let (source, symbols) = resolve_local(&output).unwrap();
        assert_eq!(
            mizar_checker::source_sequent::check_source_definitions(&source, symbols.env())
                .unwrap_err(),
            CHECKER_REFUSAL,
            "{text}"
        );
    }
}

#[test]
fn definition_structure_indexed_checks_every_guard_and_projection() {
    use mizar_checker::{
        source_sequent::{self, DefinitionRole},
        source_structure_semantics::SourceStructureSemanticsChecker,
        type_checker::{NormalizedTypeArgument, TypeHeadRef},
    };
    use mizar_core::{
        core_ir::{CoreFormulaId, ObligationSeedKind},
        elaborator::SourceStructureCoreNormalizer,
    };
    use mizar_kernel::checker::check_finite_structure;

    for names in [&["axis"][..], &["row", "column"][..]] {
        let lets = names
            .iter()
            .map(|name| format!("let {name} be set; "))
            .collect::<String>();
        let text = format!(
            "definition {lets}struct Grid[{}] where field first -> set; field second -> set; end; end;",
            names.join(",")
        );
        let output = local_source_frontend("relations", &text);
        assert!(
            output.diagnostics.is_empty(),
            "{text} {:?}",
            output.diagnostics
        );
        let (source, symbols) = resolve_local(&output).unwrap();
        let env = symbols.env();
        let sequence = source_sequent::check_source_definitions(&source, env).unwrap();
        let [item] = sequence.items() else {
            panic!("one declaration")
        };
        assert_eq!(item.kind, DefinitionRole::Structure);
        let n = names.len();
        assert_eq!(item.parameters.len(), n);
        let checked = sequence.structure(&item.symbol).unwrap();
        let direct =
            SourceStructureSemanticsChecker::check_source(output.ast.as_ref().unwrap(), env)
                .unwrap();
        assert_eq!(checked.structures(), direct.structures());
        assert_eq!(
            checked.variable_declarations(),
            direct.variable_declarations()
        );
        let [structure] = checked.structures() else {
            panic!("one structure")
        };
        assert_eq!(structure.parameters(), names);
        assert_eq!(structure.normalized_formals().len(), n);
        assert_eq!(checked.variable_declarations().len(), n);
        let core =
            SourceStructureCoreNormalizer::lower_declaration(&sequence, &item.symbol).unwrap();
        let formulas = |id| &core.formulas().get(id).unwrap().kind;
        let term = |id| &core.terms().get(id).unwrap().kind;
        let set = |id| {
            let CoreFormulaKind::TypePred { subject, ty } = formulas(id) else {
                panic!("set guard")
            };
            assert_eq!(ty.as_str(), "set");
            *subject
        };
        let conjuncts = |id| {
            let CoreFormulaKind::And(parts) = formulas(id) else {
                panic!("guard conjunction")
            };
            parts.as_slice()
        };
        let seeds = core.obligation_seeds().iter().collect::<Vec<_>>();
        assert_eq!(seeds.len(), n + 6);
        for (_, seed) in &seeds {
            assert_eq!(seed.kind, ObligationSeedKind::DefinitionCorrectness);
            assert_eq!(core.items().get(seed.owner).unwrap().symbol, item.symbol);
        }
        let goal = |i: usize| seeds[i].1.goal.unwrap();
        let [domain] = seeds[n].1.context[..] else {
            panic!("tuple domain")
        };
        let tuple = conjuncts(domain);
        assert_eq!(tuple.len(), n + 2);
        let mut fresh = std::collections::BTreeSet::new();
        for guard in tuple {
            let CoreTermKind::Var(v) = term(set(*guard)) else {
                panic!("fresh input")
            };
            assert!(fresh.insert(v));
        }
        for (i, binding) in checked.variable_declarations().iter().enumerate() {
            assert_eq!(binding.spelling(), names[i]);
            let (ty, domain, arg) = &structure.normalized_formals()[i];
            assert_eq!(*domain, Some(*ty));
            assert_eq!(
                checked.normalized_types().get(*ty).unwrap().head,
                TypeHeadRef::BuiltinSet
            );
            assert!(
                matches!(arg, NormalizedTypeArgument::Value {module,ty:t,..} if module == source.module() && t == ty)
            );
            assert_eq!(
                &checked.variable_arguments()[i],
                &(binding.symbol().clone(), arg.clone())
            );
            assert_eq!(
                core.terms().get(set(tuple[i])).unwrap().source.anchor,
                CoreSourceAnchor::SourceRange(binding.source_range())
            );
            assert!(seeds[i].1.context.is_empty());
            assert!(matches!(term(set(goal(i))),CoreTermKind::SetEnum(xs) if xs.is_empty()));
            assert_eq!(
                core.formulas().get(goal(i)).unwrap().source.anchor,
                CoreSourceAnchor::SourceRange(binding.source_range())
            );
        }

        // Check actuals structurally before the finite proof simplifies set guards.
        let same_instance = |parts: &[CoreFormulaId]| {
            parts.len() == n + 4
                && parts[..n]
                    .iter()
                    .map(|id| set(*id))
                    .eq(tuple[..n].iter().map(|id| set(*id)))
        };
        let aggregate = conjuncts(goal(n));
        assert!(same_instance(aggregate));
        if n == 2 {
            assert!(!same_instance(&aggregate[1..]));
            let mut swapped = aggregate.to_vec();
            swapped.swap(0, 1);
            assert!(!same_instance(&swapped));
        }
        let witness = seeds[n + 3].1;
        assert_eq!(witness.context, tuple[..n]);
        let [receiver_guard] = seeds[n + 4].1.context[..] else {
            panic!("full receiver guard")
        };
        let [record, empty, receiver] = [goal(n), goal(n + 3), receiver_guard].map(|id| {
            let parts = conjuncts(id);
            assert!(same_instance(parts));
            let mut subject = None;
            for (i, member) in structure.members().iter().enumerate() {
                let CoreFormulaKind::Atom { predicate, args } = formulas(parts[n + 2 * i]) else {
                    panic!("guarded field")
                };
                assert_eq!(predicate, member.symbol());
                let [base, selected] = args[..] else {
                    panic!("field edge")
                };
                assert_eq!(base, *subject.get_or_insert(base));
                assert_eq!(selected, set(parts[n + 2 * i + 1]));
                assert_eq!(
                    *term(selected),
                    CoreTermKind::Select {
                        selector: member.symbol().clone(),
                        base
                    }
                );
            }
            subject.unwrap()
        });
        assert_eq!(structure.members().len(), 2);
        let CoreTermKind::Var(v) = term(receiver) else {
            panic!("arbitrary receiver")
        };
        assert!(fresh.insert(v));
        for base in [record, empty] {
            let CoreTermKind::SetEnum(pairs) = term(base) else {
                panic!("record graph")
            };
            assert_eq!(pairs.len(), 2);
            if base == empty {
                for pair in pairs {
                    let CoreTermKind::SetEnum(edge) = term(*pair) else {
                        panic!("pair")
                    };
                    let CoreTermKind::SetEnum(values) = term(edge[1]) else {
                        panic!("doubleton")
                    };
                    assert!(matches!(term(values[1]), CoreTermKind::SetEnum(xs) if xs.is_empty()));
                }
            }
        }
        for (i, member) in structure.members().iter().enumerate() {
            let select = |base| CoreTermKind::Select {
                selector: member.symbol().clone(),
                base,
            };
            assert_eq!(seeds[n + 1 + i].1.context, [domain]);
            let CoreFormulaKind::Equals { left, right } = formulas(goal(n + 1 + i)) else {
                panic!("projection")
            };
            assert_eq!(*term(*left), select(record));
            assert_eq!(*right, set(tuple[n + i]));
            assert_eq!(seeds[n + 4 + i].1.context, [receiver_guard]);
            assert_eq!(*term(set(goal(n + 4 + i))), select(receiver));
        }
        assert_eq!(
            check_finite_structure(&core).unwrap().goals().len(),
            seeds.len()
        );
        let mut wrong = subset_core_parts(&core);
        let CoreFormulaKind::Equals { left, .. } = formulas(goal(n + 1)) else {
            unreachable!()
        };
        wrong.terms.get_mut(*left).unwrap().kind = CoreTermKind::Select {
            selector: structure.members()[1].symbol().clone(),
            base: record,
        };
        assert!(check_finite_structure(&CoreIr::try_new(wrong).unwrap()).is_none());
        let mut unsupported = subset_core_parts(&core);
        unsupported
            .obligation_seeds
            .get_mut(seeds[n + 4].0)
            .unwrap()
            .context = vec![goal(n + 3)];
        assert!(check_finite_structure(&CoreIr::try_new(unsupported).unwrap()).is_none());
        for _ in 0..2 {
            assert_eq!(
                check_source_definitions(&source, env, &VerifierPolicy::development()).unwrap(),
                std::slice::from_ref(&item.symbol)
            );
        }
    }
}

#[test]
fn definition_structure_indexed_binders_and_terms() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{All, App, Constructor, Eq, Implies, Select, True, Var},
    };
    let owner = "definition let i be set; let j be set;
        struct Entry[i,j] where field first -> set; field second -> set; end; end;";
    let pair = "Entry[b,a](second: b, first: a)";
    let prefix = format!("{owner} theorem Get: for a,b being set holds");
    let text = format!(
        "{prefix} for x being Entry[b,a] holds
        x.second = b implies x.second = {pair}.second;"
    );
    let output = local_source_frontend("relations", &text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence = source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    let [(True, All(a, body))] = sequence.items()[1].cases.as_slice() else {
        panic!("first set binder")
    };
    let All(b, body) = body.as_ref() else {
        panic!("second set binder")
    };
    let All(x, body) = body.as_ref() else {
        panic!("indexed binder")
    };
    assert_ne!(a, b);
    let indices = vec![Var(*b), Var(*a)];
    let second =
        |base: source_sequent::DefinitionExpr| Select(0, indices.clone(), 1, base.into()).into();
    let tuple = Constructor(0, indices.clone(), vec![Var(*a), Var(*b)]);
    assert_eq!(
        **body,
        Implies(
            App(0, vec![Var(*b), Var(*a), Var(*x)]).into(),
            Implies(
                Eq(second(Var(*x)), Var(*b).into()).into(),
                Eq(second(Var(*x)), second(tuple)).into(),
            )
            .into(),
        )
    );
    let ids = sequence
        .items()
        .iter()
        .map(|item| item.symbol.clone())
        .collect::<Vec<_>>();
    for _ in 0..2 {
        assert_eq!(
            check_source_definitions(&source, symbols.env(), &VerifierPolicy::development())
                .unwrap(),
            ids
        );
    }

    for claim in [
        "ex x being Entry[a,a] st x = x".to_owned(),
        format!("ex x being Entry[b,a] st x = {pair} & x.first = a"),
        // §18.2.6. The outer variable occurs only in an index beneath a binder.
        "ex t being set st t = a & (for z being set holds
            Entry[t,z](first:{},second:{}) = Entry[a,z](first:{},second:{}))"
            .to_owned(),
    ] {
        admit(&format!("{prefix} {claim};")).unwrap();
    }
    let predicate = "definition let a be set; let b be set; let x be Entry[b,a];
        assume x.first in b; pred Used: used(a,b,x) means x = x; end;";
    let caller = format!("{owner} {predicate} theorem Call: for u,v being set holds");
    for call in [
        "for y being Entry[u,v] holds y.first in u implies (used(v,u,y) iff used(v,u,y))",
        "v in u implies (used(v,u,Entry[u,v](first:v,second:u)) iff used(v,u,Entry[u,v](second:u,first:v)))",
    ] {
        admit(&format!("{caller} {call};")).unwrap();
    }
    assert_eq!(
        admit(&format!(
            "{caller} for y being Entry[u,v] holds used(v,u,y);"
        ))
        .unwrap_err(),
        "kernel.definition.application_guard"
    );
    let single = "definition let i be set; struct Box[i] where field item -> set; end; end;
        definition func ZeroDef: zero -> set equals {}; end;
        definition let a,b be set; assume a in b; func F: guarded(a,b) -> set equals b; end;
        theorem Test: for a,b being set holds";
    for claim in [
        "Box[guarded(a,b)](item:a).item = Box[zero](item:a).item",
        "for x being Box[guarded(a,b)] holds x.item = x.item",
    ] {
        admit(&format!("{single} a in b implies ({claim});")).unwrap();
        assert_eq!(
            admit(&format!("{single} {claim};")).unwrap_err(),
            "kernel.definition.application_guard"
        );
    }
}

// EN §§3.5, 5.6, 10.5. A type-shaped bracket argument is still a term.
#[test]
fn definition_structure_result_is_not_a_set_index() {
    let source = "definition struct Record where field data -> set; end; end;
        definition let i be set; struct Entry[i] where field item -> set; end; end;
        definition func Key: key -> set equals {}; end;
        theorem Use: for x being Entry[key] holds x = x;";
    admit(source).unwrap();
    assert_eq!(
        admit(&source.replace(
            "key -> set equals {}",
            "key -> Record equals Record(data: {})"
        ))
        .unwrap_err(),
        "checker.definition.operand_type"
    );

    let nested = "definition let i be set; struct Cell[i] where field data -> set; end; end;
        definition struct Packet where field k -> set; field body -> Cell[k]; end; end;";
    admit(nested).unwrap();
    assert_eq!(
        admit(&format!(
            "{nested} definition let x be set;
            func Make: make(x) -> Packet equals Packet(k: x, body: Cell[x](data: x)); end;"
        ))
        .unwrap_err(),
        "checker.definition.result_type"
    );
}

#[test]
fn definition_structure_indexed_use_refusals() {
    let owner = "definition let i be set; let j be set;
        struct Entry[i,j] where field first -> set; field second -> set; end; end;";
    let other = owner.replace("Entry", "Other");
    let prefix = format!(
        "{owner} {other}
        definition struct Plain where field item -> set; end; end;
        definition let i,j be set; let x be Entry[i,j]; pred P: used(i,j,x) means x = x; end;
        definition let i,j be set; assume i in j; func F: guarded(i,j) -> set equals j; end;
        theorem Bad: for a,b being set holds"
    );
    let wrong_type = "checker.definition.operand_type";
    for (claim, reason) in [
        ("for x being Entry[a] holds x = x", CHECKER_REFUSAL),
        ("Entry[a,b,a](first:a,second:b).first = a", CHECKER_REFUSAL),
        ("for x being Plain[a] holds x = x", CHECKER_REFUSAL),
        ("Plain[a](item:a).item = a", CHECKER_REFUSAL),
        ("Entry[a,b](first:a).first = a", CHECKER_REFUSAL),
        (
            "for x being Entry[a,k] holds x = x",
            "checker.definition.unknown",
        ),
        (
            "for x being object holds Entry[a,x](first:a,second:b).first = a",
            wrong_type,
        ),
        (
            "for x being Plain holds for y being Entry[x,a] holds y = y",
            wrong_type,
        ),
        ("for x being Other[a,b] holds used(a,b,x)", wrong_type),
        (
            "a = b implies used(a,b,Entry[b,a](first:a,second:b))",
            wrong_type,
        ),
        (
            "Entry[a,b](first:a,second:guarded(a,b)).first = a",
            "kernel.definition.application_guard",
        ),
    ] {
        assert_eq!(
            admit(&format!("{prefix} {claim};")).unwrap_err(),
            reason,
            "{claim}"
        );
    }
    for claim in [
        "Entry[a,b](first:a,second:b).second = a",
        "ex x being Entry[a,b] st x = Entry[b,a](first:a,second:b)",
        "Entry[a,b](first:a,second:b) = Entry[b,a](first:a,second:b)",
        "Entry[a,b](first:a,second:b) <> Entry[b,a](first:a,second:b)",
    ] {
        assert_eq!(
            admit(&format!("{prefix} {claim};")).unwrap_err(),
            "kernel.theorem.unproved",
            "{claim}"
        );
    }
}

// EN 5.8.4–5. Keep the original source alive through comparison. No theorem
// admission, citations or assumed field equations participate in these cases.
fn em_compare(
    claim: &str,
    inspect: impl FnOnce(&mizar_checker::source_sequent::DefinitionSequence<'_>),
) {
    let text = format!(
        "definition let i be set; let j be set;
        struct Vane[i,j] where field hue -> set; field rim -> set; end; end;
        definition let k be set;
        struct RackUnit[k] where field pin -> set; field tile -> Vane[pin,k]; end; end;
        theorem Inspect: for a,b,c being set holds {claim};"
    );
    let output = local_source_frontend("em_image", &text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence =
        mizar_checker::source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    assert_eq!(sequence.source().source_id(), source.source_id());
    assert_eq!(sequence.items().len(), 3);
    inspect(&sequence);
}

#[test]
fn em_exact_projected_constructor() {
    use mizar_checker::source_sequent::DefinitionExpr::{All, Eq, True};
    use mizar_proof::status::compare_exact_structure_equality as compare;
    em_compare(
        "RackUnit[b](tile:RackUnit[b](pin:a,tile:Vane[a,b](rim:c,hue:b)).tile,pin:a)
         = RackUnit[b](pin:a,tile:Vane[a,b](hue:b,rim:c))",
        |sequence| {
            let theorem = &sequence.items()[2];
            let [(True, original)] = theorem.cases.as_slice() else {
                panic!("goal")
            };
            let mut goal = original;
            while let All(_, body) = goal {
                goal = body;
            }
            assert!(matches!(goal, Eq(x,y) if x != y));
            let policy = VerifierPolicy::development();
            assert_eq!(compare(sequence, &theorem.symbol, &policy), Ok(None));
            assert_eq!(
                compare(sequence, &sequence.items()[0].symbol, &policy).unwrap_err(),
                "comparison theorem owner"
            );
            let wrong = policy.with_checker_schema_version(99);
            assert_eq!(
                compare(sequence, &theorem.symbol, &wrong),
                Ok(Some((original, "declaration policy")))
            );
        },
    );
}

#[test]
fn em_exact_parent_view() {
    use mizar_checker::source_sequent::DefinitionExpr::Var;
    use mizar_proof::status::compare_exact_structure_equality as compare;
    // A guarded parent may have more fields. Even reconstruction from all
    // visible projections cannot identify it with the parent aggregate.
    em_compare(
        "for p being Vane[a,b] holds p = Vane[a,b](rim:p.rim,hue:p.hue)",
        |sequence| {
            let open = compare(
                sequence,
                &sequence.items()[2].symbol,
                &VerifierPolicy::development(),
            )
            .unwrap();
            assert!(
                matches!(open, Some((Var(_), "constructor image"))),
                "{open:?}"
            );
        },
    );
}

#[test]
fn em_exact_missing_nested_image() {
    use mizar_checker::source_sequent::DefinitionExpr::Var;
    use mizar_proof::status::compare_exact_structure_equality as compare;
    em_compare(
        "for p being Vane[a,b] holds RackUnit[b](pin:a,tile:Vane[a,b](hue:p.hue,rim:p.rim))
         = RackUnit[b](pin:a,tile:p)",
        |sequence| {
            let open = compare(
                sequence,
                &sequence.items()[2].symbol,
                &VerifierPolicy::development(),
            )
            .unwrap();
            assert!(
                matches!(open, Some((Var(_), "constructor image"))),
                "{open:?}"
            );
        },
    );
}

#[test]
fn em_exact_instance_and_field_mismatches() {
    use mizar_proof::status::compare_exact_structure_equality as compare;
    for (claim, missing) in [
        (
            "Vane[a,b](hue:a,rim:c) = Vane[b,a](hue:a,rim:c)",
            "same structure instance",
        ),
        (
            "Vane[a,b](hue:a,rim:c) = Vane[a,b](hue:a,rim:b)",
            "field equality",
        ),
        (
            "Vane[a,b](hue:a,rim:c) <> Vane[b,a](hue:a,rim:c)",
            "unsupported goal",
        ),
        (
            "Vane[a,b](hue:Vane[a,b](hue:a,rim:{}).hue,rim:b) = Vane[a,b](hue:a,rim:b)",
            "unsupported term",
        ),
    ] {
        em_compare(claim, |sequence| {
            let open = compare(
                sequence,
                &sequence.items()[2].symbol,
                &VerifierPolicy::development(),
            )
            .unwrap();
            assert_eq!(open.map(|(_, reason)| reason), Some(missing), "{claim}");
        });
    }
}

// The second selector has a projected base, outside direct projection.
const EM_TIP: &str = "Pouch[u,v](tag:u,pen:Pen[u,v](tip:Nib[u,v](ink:w))).pen.tip";

fn em_transport(
    equation: &str,
    goal: &str,
    inspect: impl FnOnce(&mizar_checker::source_sequent::DefinitionSequence<'_>),
) {
    let text = format!(
        "definition let i be set; let j be set;
         struct Nib[i,j] where field ink -> set; end; end;
         definition let i be set; let j be set;
         struct Pen[i,j] where field tip -> Nib[i,j]; end; end;
         definition let i be set; let j be set;
         struct Pouch[i,j] where field tag -> set; field pen -> Pen[i,j]; end; end;
         definition let i be set; let j be set;
         struct Sleeve[i,j] where field tag -> set; field pen -> Pen[i,j]; end; end;
         theorem Supply: for u,v,w being set holds {equation};
         theorem Inspect: for a,b,c being set holds {goal};"
    );
    let output = local_source_frontend("em_transport", &text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence =
        mizar_checker::source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    assert_eq!(sequence.items().len(), 6);
    inspect(&sequence);
}

#[test]
fn em_transport_verified_tip() {
    use mizar_proof::status::compare_exact_structure_equality as compare;
    em_transport(
        &format!("{EM_TIP} = Nib[u,v](ink:w)"),
        "Pen[a,b](tip:Nib[a,b](ink:c)) =
         Pen[a,b](tip:Pouch[a,b](tag:a,pen:Pen[a,b](tip:Nib[a,b](ink:c))).pen.tip)",
        |sequence| {
            assert!(mizar_kernel::checker::check_definitions(sequence).is_ok());
            let target = &sequence.items()[5].symbol;
            assert_eq!(
                compare(sequence, target, &VerifierPolicy::development()),
                Ok(None)
            );
        },
    );
}

#[test]
fn em_transport_unrelated_or_incomplete() {
    use mizar_checker::source_sequent::DefinitionExpr::Select;
    use mizar_proof::status::compare_exact_structure_equality as compare;

    let tip = "Pouch[a,b](tag:a,pen:Pen[a,b](tip:Nib[a,b](ink:c))).pen.tip";
    let law = format!("Nib[u,v](ink:w) = {EM_TIP}");
    let goal = format!("{tip} = Nib[a,b](ink:c)");
    let inner = format!("Pen[u,v](tip:{EM_TIP})");
    let nested = format!("Pen[a,b](tip:{tip})");
    // Even a successful Kernel check of both rows cannot attach an equation
    // to another owner, another ordered instance or a different discarded field.
    for (proof, target, reason) in [
        (
            law.clone(),
            goal.replace("Pouch", "Sleeve"),
            "projection equation",
        ),
        (
            law.clone(),
            goal.replace("[a,b]", "[b,a]"),
            "projection equation",
        ),
        (law, goal.replace("tag:a", "tag:b"), "projection equation"),
        (
            format!("{EM_TIP}.ink = w"),
            goal.clone(),
            "constructor equality",
        ),
        (
            format!("u = v implies {EM_TIP} = Nib[u,v](ink:w)"),
            goal.clone(),
            "unconditional equality",
        ),
        // Equal outer records do not prove an image for their selected tips.
        (
            format!("Pouch[u,v](tag:w,pen:{inner}).pen = {inner}"),
            format!("Pouch[a,b](tag:c,pen:{nested}).pen = {nested}"),
            "projection equation",
        ),
    ] {
        em_transport(&proof, &target, |sequence| {
            mizar_kernel::checker::check_definitions(sequence).unwrap();
            let item = &sequence.items()[5];
            let (term, why) = compare(sequence, &item.symbol, &VerifierPolicy::development())
                .unwrap()
                .unwrap();
            assert_eq!(why, reason, "{proof}, {target}");
            if why == "projection equation" {
                assert!(matches!(term, Select(..)));
            }
        });
    }

    // One false producer with an independently true consumer, then a false
    // equation matching the target exactly. Neither may yield evidence.
    for target in [
        goal.clone(),
        goal.replace(" = Nib[a,b](ink:c)", " = Nib[a,b](ink:b)"),
    ] {
        em_transport(
            &format!("{EM_TIP} = Nib[u,v](ink:v)"),
            &target,
            |sequence| {
                assert_eq!(
                    mizar_kernel::checker::check_definitions(sequence).unwrap_err(),
                    "kernel.theorem.unproved"
                );
                let original = &sequence.items()[4].cases[0].1;
                assert_eq!(
                    compare(
                        sequence,
                        &sequence.items()[5].symbol,
                        &VerifierPolicy::development()
                    ),
                    Ok(Some((original, "unverified equality")))
                );
            },
        );
    }

    em_transport(
        &format!("{EM_TIP} = Nib[u,v](ink:w)"),
        &format!(
            "Pouch[a,b](tag:b,pen:Pen[a,b](tip:{tip})) =
                 Pouch[a,b](tag:b,pen:Pen[a,b](tip:Nib[a,b](ink:c)))"
        ),
        |sequence| {
            let policy = VerifierPolicy::development().with_checker_schema_version(99);
            assert_eq!(
                compare(sequence, &sequence.items()[5].symbol, &policy),
                Ok(Some((&sequence.items()[4].cases[0].1, "equality policy")))
            );
        },
    );
}

const EM_DEPENDENT: &str = "definition let i be set; let j be set;
    struct Stamp[i,j] where field ink -> set; end; end;
    definition let j be set;
    struct Page[j] where field key -> set; field mark -> Stamp[key,j]; end; end;
    definition let j be set;
    struct Book[j] where field page -> Page[j]; end; end;
    definition let i be set; let j be set;
    struct Seal[i,j] where field mark -> Stamp[i,j]; end; end;";

fn em_dependent_claim(key: &str) -> String {
    let page = format!("Book[b](page:Page[b](mark:Stamp[{key},b](ink:c),key:{key})).page");
    let seal = format!("Seal[{page}.key,b]");
    format!("{seal}(mark:{page}.mark) = {seal}(mark:Stamp[{page}.key,b](ink:c))")
}

#[test]
fn em_dependent_nested_image() {
    use mizar_proof::status::compare_exact_structure_equality as compare;

    let page = "Book[v](page:Page[v](key:u,mark:Stamp[u,v](ink:w))).page";
    let text = format!(
        "{EM_DEPENDENT}
         theorem Supply: for u,v,w being set holds {page}.mark = Stamp[{page}.key,v](ink:w);
         theorem Inspect: for a,b,c being set holds {};",
        em_dependent_claim("a")
    );
    let output = local_source_frontend("em_dependent", &text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence =
        mizar_checker::source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    assert_eq!(sequence.items().len(), 6);
    mizar_kernel::checker::check_definitions(&sequence).unwrap();
    assert_eq!(
        compare(
            &sequence,
            &sequence.items()[5].symbol,
            &VerifierPolicy::development()
        ),
        Ok(None)
    );
}

#[test]
fn em_dependent_transport_limits() {
    use mizar_checker::source_sequent::{DefinitionExpr::Select, check_source_definitions};
    use mizar_proof::status::compare_exact_structure_equality as compare;

    let page = "Book[v](page:Page[v](key:u,mark:Stamp[u,v](ink:w))).page";
    let supply = format!(
        "theorem Supply: for u,v,w being set holds {page}.mark = Stamp[{page}.key,v](ink:w)"
    );
    let goal = em_dependent_claim("a");
    let nested = format!(
        "{supply} proof let u,v,w be set;
         Witness: (ex z being Stamp[{page}.key,v] st z = {page}.mark)
         proof take Stamp[{page}.key,v](ink:w); thus thesis; end;
         thus thesis; end;"
    );
    for (law, claim, reason) in [
        // Both equalities are independently true. Changing the earlier
        // field changes the actual of mark, even with the same ink.
        (
            format!("{supply};"),
            em_dependent_claim("c"),
            "projection equation",
        ),
        (String::new(), goal.clone(), "projection equation"),
        (nested, goal, "equality source"),
    ] {
        let text =
            format!("{EM_DEPENDENT} {law} theorem Inspect: for a,b,c being set holds {claim};");
        let output = local_source_frontend("em_dependent", &text);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let (source, symbols) = resolve_local(&output).unwrap();
        let sequence = check_source_definitions(&source, symbols.env()).unwrap();
        mizar_kernel::checker::check_definitions(&sequence).unwrap();
        let target = &sequence.items().last().unwrap().symbol;
        let (term, why) = compare(&sequence, target, &VerifierPolicy::development())
            .unwrap()
            .unwrap();
        assert_eq!(why, reason);
        if reason == "equality source" {
            assert!(sequence.proof(4).is_some());
            assert_eq!(term, &sequence.items()[4].cases[0].1);
        } else {
            assert!(matches!(term, Select(2, _, 0, _)));
        }
    }
    let swapped = em_dependent_claim("a").replace("Stamp[a,b]", "Stamp[b,a]");
    let text = format!("{EM_DEPENDENT} theorem Inspect: for a,b,c being set holds {swapped};");
    let output = local_source_frontend("em_dependent", &text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let (source, symbols) = resolve_local(&output).unwrap();
    assert_eq!(
        check_source_definitions(&source, symbols.env()).unwrap_err(),
        "checker.definition.operand_type"
    );
}

const EM_TABLET: &str = "definition
    struct Tablet where field face -> set; field edge -> set; property stamp -> set; end;
    struct Tray where field tile -> Tablet; end;
    end;";
const EM_BODY: &str = "definition let t be Tablet; property t.stamp equals t.face; end;";

fn em_tablet(law: &str, image: &str) -> String {
    format!(
        "{EM_TABLET} {EM_BODY}
         theorem MarkLaw: for x,y being set holds {law}
         proof let x,y be set; thus {law}; end;
         theorem Image: for a,b being set holds {image}
         proof let a,b be set; thus {image}; end;"
    )
}

#[test]
fn em_complete_property_image() {
    use mizar_checker::source_structure_semantics::SourceStructureSemanticsChecker;
    use mizar_core::{
        core_ir::{CoreSourceRef, ObligationSeedKind as K},
        elaborator::SourceStructureCoreNormalizer,
    };
    use mizar_proof::status::check_source_structure_views;

    let text = em_tablet(
        "Tablet(face:x,edge:y).stamp = x",
        "Tray(tile:Tablet(edge:b,face:a)).tile = Tablet(face:a,edge:b)",
    );
    let output = local_source_frontend("em_tablet", &text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let (_, symbols) = resolve_local(&output).unwrap();
    let ast = output.ast.as_ref().unwrap();
    let checked = SourceStructureSemanticsChecker::check_source(ast, symbols.env()).unwrap();
    let tablet = &checked.structures()[0];
    let (field, body) = tablet.members()[2].implementation().unwrap();
    assert_eq!(field, tablet.members()[0].symbol());
    let core = SourceStructureCoreNormalizer::lower_views(&checked).unwrap();
    let policy = VerifierPolicy::development();
    let goals = check_source_structure_views(ast, symbols.env(), &core, &policy).unwrap();
    assert!(
        goals
            .iter()
            .copied()
            .eq(core.obligation_seeds().iter().map(|(id, _)| id))
    );

    // One implementation law, then the guards of each operand and both
    // equalities (statements and conclusions). These IDs stay local.
    assert_eq!(checked.terms().len(), 8);
    let mut seeds = core
        .obligation_seeds()
        .iter()
        .map(|(_, seed)| (seed.kind.clone(), seed.source.clone()));
    assert_eq!(
        seeds.next(),
        Some((K::DefinitionCorrectness, CoreSourceRef::direct(body)))
    );
    for term in checked.terms() {
        assert_eq!(
            seeds.next(),
            Some((
                K::CheckerInitial,
                CoreSourceRef::direct(term.source_range())
            ))
        );
    }
    assert_eq!(checked.claims().len(), 2);
    for claim in checked.claims() {
        assert!(claim.premises().is_empty());
        assert_eq!(claim.conclusions().len(), 1);
        for goal in [claim.proposition(), &claim.conclusions()[0]] {
            assert_eq!(
                seeds.next(),
                Some((K::TheoremProof, CoreSourceRef::direct(goal.source_range())))
            );
        }
    }
    assert_eq!(seeds.next(), None);
    assert_eq!(
        check_source_structure_views(
            ast,
            symbols.env(),
            &core,
            &policy.with_checker_schema_version(99)
        ),
        Err("structures.proof.native_policy_rejected".into())
    );
}

#[test]
fn em_property_image_limits() {
    use mizar_checker::source_structure_semantics::{
        SourceStructurePayloadError as Error, SourceStructureSemanticsChecker,
    };
    use mizar_core::elaborator::SourceStructureCoreNormalizer;
    use mizar_proof::status::check_source_structure_views;

    let law = "Tablet(face:x,edge:y).stamp = x";
    let image = "Tray(tile:Tablet(edge:b,face:a)).tile = Tablet(face:a,edge:b)";
    let broad = "z = Tablet(face:z.face,edge:z.edge)";
    for text in [
        // A false property law, then equal property results but unequal stored edges.
        em_tablet("Tablet(face:x,edge:y).stamp = y", image),
        em_tablet(
            law,
            "Tray(tile:Tablet(edge:b,face:a)).tile = Tablet(face:a,edge:a)",
        ),
        format!(
            "{EM_TABLET} {EM_BODY}
             theorem Rebuild: for z being Tablet holds {broad}
             proof let z be Tablet; thus {broad}; end;"
        ),
    ] {
        let output = local_source_frontend("em_tablet", &text);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let (_, symbols) = resolve_local(&output).unwrap();
        let ast = output.ast.as_ref().unwrap();
        let checked = SourceStructureSemanticsChecker::check_source(ast, symbols.env()).unwrap();
        let core = SourceStructureCoreNormalizer::lower_views(&checked).unwrap();
        assert_eq!(
            check_source_structure_views(ast, symbols.env(), &core, &VerifierPolicy::development()),
            Err("structures.proof.finite_derivation_refused".into()),
            "{text}"
        );
    }

    // Isolate the constructor, without any property access in the theorem.
    for (body, fields, reason) in [
        ("", "face:a,edge:b", Error::UnsupportedShape),
        (EM_BODY, "face:a,edge:b,stamp:a", Error::InvalidIdentity),
    ] {
        let claim = format!("Tablet({fields}) = Tablet(edge:b,face:a)");
        let text = format!(
            "{EM_TABLET} {body} theorem Build: for a,b being set holds {claim}
             proof let a,b be set; thus {claim}; end;"
        );
        let output = local_source_frontend("em_tablet", &text);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let (_, symbols) = resolve_local(&output).unwrap();
        assert_eq!(
            SourceStructureSemanticsChecker::check_source(
                output.ast.as_ref().unwrap(),
                symbols.env()
            )
            .unwrap_err(),
            reason.to_string()
        );
    }
}

const DEPENDENT: &str = "definition let i be set; let j be set;
    struct Entry[i,j] where field item -> set; end; end;
    definition struct Frame where field first -> set; field second -> set;
    field data -> Entry[first,second]; end; end;";

#[test]
fn definition_structure_dependent_fields() {
    let text = format!(
        "{DEPENDENT} theorem Get: for a,b,c being set holds
        Frame(data:Entry[a,b](item:c),second:b,first:a).data.item = c;"
    );
    let output = local_source_frontend("relations", &text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence =
        mizar_checker::source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    let [entry, frame, theorem] = sequence.items() else {
        panic!("two declarations and a client")
    };
    let expected = [&entry.symbol, &frame.symbol, &theorem.symbol];
    for _ in 0..2 {
        let ids = check_source_definitions(&source, symbols.env(), &VerifierPolicy::development())
            .unwrap();
        assert!(ids.iter().eq(expected));
    }

    use mizar_checker::{
        source_structure_semantics::SourceStructureType, type_checker::NormalizedTypeArgument,
    };
    use mizar_core::elaborator::SourceStructureCoreNormalizer;
    use mizar_kernel::checker::check_finite_structure;
    let layout = sequence.structure(&frame.symbol).unwrap();
    let [inner, outer] = layout.structures() else {
        panic!("field dependency")
    };
    assert_eq!(inner.symbol(), &entry.symbol);
    assert_eq!(outer.symbol(), &frame.symbol);
    let SourceStructureType::Normalized {
        symbol: Some(symbol),
        application,
    } = outer.members()[2].ty()
    else {
        panic!("dependent field")
    };
    assert_eq!(symbol, &entry.symbol);
    let args = &layout.normalized_types().get(*application).unwrap().args;
    assert_eq!(args.len(), 2);
    for (arg, field) in args.iter().zip(outer.members()) {
        assert!(
            matches!(arg, NormalizedTypeArgument::Field{owner, selector, ..}
            if owner == &frame.symbol && selector == field.symbol())
        );
    }

    // §5.8.2/4. Inspect dependency positions before TG set guards simplify.
    let core = SourceStructureCoreNormalizer::lower_declaration(&sequence, &frame.symbol).unwrap();
    let seeds = core.obligation_seeds().iter().collect::<Vec<_>>();
    assert_eq!(check_finite_structure(&core).unwrap().goals().len(), 8);
    for (_, seed) in &seeds {
        assert_eq!(core.items().get(seed.owner).unwrap().symbol, frame.symbol);
    }
    let parts = |id| {
        let CoreFormulaKind::And(parts) = &core.formulas().get(id).unwrap().kind else {
            panic!("conjuncts")
        };
        parts
    };
    let set = |id| {
        let CoreFormulaKind::TypePred { subject, ty } = &core.formulas().get(id).unwrap().kind
        else {
            panic!("type guard")
        };
        assert_eq!(ty.as_str(), "set");
        *subject
    };
    let tuple = parts(seeds[0].1.context[0]);
    let inputs = parts(tuple[2]);
    let result = parts(seeds[7].1.goal.unwrap());
    let CoreFormulaKind::Atom { predicate, args } =
        &core.formulas().get(seeds[7].1.context[0]).unwrap().kind
    else {
        panic!("receiver guard")
    };
    assert_eq!(predicate, &frame.symbol);
    for i in 0..2 {
        assert_eq!(set(inputs[i]), set(tuple[i]));
        assert_eq!(
            core.terms().get(set(result[i])).unwrap().kind,
            CoreTermKind::Select {
                selector: outer.members()[i].symbol().clone(),
                base: args[0],
            }
        );
    }
    let witness = seeds[4].1;
    assert!(witness.context.is_empty());
    let CoreFormulaKind::Atom { args, .. } =
        &core.formulas().get(witness.goal.unwrap()).unwrap().kind
    else {
        panic!("witness guard")
    };
    let elements = |id| {
        let CoreTermKind::SetEnum(xs) = &core.terms().get(id).unwrap().kind else {
            panic!("finite record")
        };
        xs
    };
    let pair = elements(args[0])[2];
    let data = elements(elements(pair)[1])[1];
    assert_eq!(elements(data).len(), 1);
    let mut broken = subset_core_parts(&core);
    broken.terms.get_mut(data).unwrap().kind = CoreTermKind::SetEnum(vec![]);
    assert!(check_finite_structure(&CoreIr::try_new(broken).unwrap()).is_none());
    let mut unguarded = subset_core_parts(&core);
    unguarded
        .obligation_seeds
        .get_mut(seeds[7].0)
        .unwrap()
        .context
        .clear();
    assert!(check_finite_structure(&CoreIr::try_new(unguarded).unwrap()).is_none());
}

#[test]
fn definition_structure_dependent_uses() {
    let indexed = "definition let i be set;
        struct Packet[i] where field key -> set; field body -> Entry[key,i]; end; end;
        definition let j be set;
        struct Wrap[j] where field part -> Packet[j]; end; end;";
    let call = "definition let i,j be set; let v be Entry[i,j]; assume v.item in i;
        pred Used: used(i,j,v) means v.item in i; end;";
    let prefix = format!("{DEPENDENT} {indexed} {call} theorem Use: for a,b,c being set holds");
    let tuple = "Frame(first:a,second:b,data:Entry[a,b](item:c))";
    for claim in [
        "ex x being Frame st x = x".to_owned(),
        format!("ex x being Frame st x = {tuple} & x.data.item = c"),
        "for v being Entry[a,b] holds Frame(data:v,second:b,first:a).data = v".into(),
        "for x being Frame holds Frame(data:x.data,first:x.first,second:x.second).data = x.data"
            .into(),
        "for x being Frame holds x.data.item in x.first implies
         (used(x.first,x.second,x.data) iff used(x.first,x.second,x.data))"
            .into(),
        "for x being Wrap[b] holds x.part.body.item in x.part.key implies
         (used(x.part.key,b,x.part.body) iff used(x.part.key,b,x.part.body))"
            .into(),
        "for x being Frame holds for y being Entry[x.first,x.second] holds
         Frame(data:y,second:x.second,first:x.first).data = y"
            .into(),
        "Wrap[b](part:Packet[b](body:Entry[a,b](item:c),key:a)).part.body.item = c".into(),
    ] {
        admit(&format!("{prefix} {claim};")).unwrap_or_else(|e| panic!("{claim}: {e}"));
    }
    let repeated = DEPENDENT.replace("[first,second]", "[second,second]");
    admit(&format!(
        "{repeated} theorem Rep: for a,b being set holds
        Frame(first:a,second:b,data:Entry[b,b](item:a)).data.item = a;"
    ))
    .unwrap();
    let ty = "checker.definition.operand_type";
    for (claim, reason) in [
        (
            "a=b implies Frame(data:Entry[b,a](item:c),second:b,first:a).first = a",
            ty,
        ),
        ("Packet[b](key:a,body:Entry[a,c](item:{})).key = a", ty),
        (
            "for x being Wrap[b] holds used(x.part.key,a,x.part.body)",
            ty,
        ),
        (
            "Frame(first:a,second:b,data:Packet[b](key:a,body:Entry[a,b](item:c))).first = a",
            ty,
        ),
        ("Frame(first:a,second:b,data:c).first = a", ty),
        (
            "for x being Frame holds Entry[x.data,b](item:c).item = c",
            ty,
        ),
        (
            "for x,y being Frame holds used(y.first,x.second,x.data)",
            ty,
        ),
        ("Frame(first:a,second:b).first = a", CHECKER_REFUSAL),
        (
            "for x being Frame holds used(x.first,x.second,x.data)",
            "kernel.definition.application_guard",
        ),
        (
            "for x being Frame holds x = Frame(first:x.first,second:x.second,data:x.data)",
            "kernel.theorem.unproved",
        ),
    ] {
        assert_eq!(
            admit(&format!("{prefix} {claim};")).unwrap_err(),
            reason,
            "{claim}"
        );
    }
    for claim in [
        format!("{tuple}.data.item = b"),
        format!("ex x being Frame st x = {tuple} & x.data.item = a"),
    ] {
        assert_eq!(
            admit(&format!("{prefix} {claim};")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
    let guarded =
        "definition let i,j be set; assume i in j; func F: guarded(i,j) -> set equals i; end;";
    let discarded = format!(
        "{DEPENDENT} {guarded} theorem Get: for a,b being set holds
        Frame(first:a,second:b,data:Entry[a,b](item:guarded(a,b))).first = a;"
    );
    assert_eq!(
        admit(&discarded).unwrap_err(),
        "kernel.definition.application_guard"
    );
    admit(&discarded.replace("holds", "holds a in b implies")).unwrap();
    for bad in [
        DEPENDENT.replace("first,second", "i,second"),
        DEPENDENT.replace("first,second", "data,second"),
        DEPENDENT.replace("first,second", "second"),
        DEPENDENT.replace("Entry[first", "Frame[first"),
        DEPENDENT
            .replace("field second -> set;", "")
            .replace("second];", "second]; field second -> set;"),
        DEPENDENT.replace(
            "field second -> set;",
            "field second -> Entry[first,first];",
        ),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), CHECKER_REFUSAL, "{bad}");
    }
}

#[test]
fn definition_structure_predicate_fields() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{All, And, App, Implies, Member, Select, True, Var},
    };
    let text = "definition
  struct FolSignature where
    field functions -> set;
    field predicates -> set;
    field function_arities -> set;
    field predicate_arities -> set;
  end;
end;
definition let A,B be set; pred Graph: graph(A,B) means A = B; end;
definition
  let S be FolSignature;
  pred FolSignatureDef: fol_signature(S) means
    (for f being set st f in S.functions holds f in S.function_arities) &
    graph(S.predicate_arities, S.predicates);
end;
definition let x be object; let T be FolSignature;
  pred Client: client(x,T) means fol_signature(T) & x in T.functions;
end;";
    let renamed = text.replace("FolSignature", "Language").replace(
        "functions -> set;\n    field predicates",
        "predicates -> set;\n    field functions",
    );
    for (src, functions, predicates) in [(text, 0, 1), (&renamed, 1, 0)] {
        let output = local_source_frontend("syntax", src);
        let (source, symbols) = resolve_local(&output).unwrap();
        let sequence = source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
        let [_, _, predicate, client] = sequence.items() else {
            panic!("four definitions")
        };
        assert_eq!(predicate.parameters, [App(0, vec![Var(0)])]);
        let [(True, And(left, right))] = predicate.cases.as_slice() else {
            panic!("conjunction")
        };
        let All(f, body) = left.as_ref() else {
            panic!("nested quantifier")
        };
        assert_ne!(*f, 0);
        let field = |i| Select(0, vec![], i, Var(0).into());
        assert_eq!(
            **body,
            Implies(
                Member(Var(*f).into(), field(functions).into()).into(),
                Member(Var(*f).into(), field(2).into()).into()
            )
        );
        assert_eq!(**right, App(1, vec![field(3), field(predicates)]));
        assert_eq!(client.parameters, [True, App(0, vec![Var(1)])]);
        assert_eq!(
            client.cases,
            [(
                True,
                And(
                    App(2, vec![Var(1)]).into(),
                    Member(
                        Var(0).into(),
                        Select(0, vec![], functions, Var(1).into()).into()
                    )
                    .into()
                )
            )]
        );
        let ids = sequence
            .items()
            .iter()
            .map(|row| row.symbol.clone())
            .collect::<Vec<_>>();
        for _ in 0..2 {
            assert_eq!(
                check_source_definitions(&source, symbols.env(), &VerifierPolicy::development())
                    .unwrap(),
                ids
            );
        }
    }
}

#[test]
fn definition_structure_guarded_calls() {
    let owner = "definition struct Box where field data -> set; field keys -> set; end; end;";
    let guarded = "definition let S be Box; assume S.keys in S.data;
        pred Used: used(S) means S = S; end;";
    let client = "pred Client: client(T,U) means used(U); end;";
    let start = format!("{owner} {guarded} definition let T,U be Box;");
    admit(&format!("{start} assume U.keys in U.data; {client}")).unwrap();
    for guard in ["", "assume T.keys in T.data;", "assume U.data in U.keys;"] {
        assert_eq!(
            admit(&format!("{start} {guard} {client}")).unwrap_err(),
            "kernel.definition.application_guard"
        );
    }

    let other = "definition struct Bag where field data -> set; field content -> set; end; end;";
    assert_eq!(
        admit(&format!("{owner} {other} theorem Bad: for x being Box holds for y being Bag holds x.data = y.data;")).unwrap_err(),
        "kernel.theorem.unproved"
    );
    for (body, reason) in [
        (
            "let x be set; pred P: check(x) means x.data = x;",
            "checker.definition.operand_type",
        ),
        (
            "let x be object; pred P: check(x) means x.data = x;",
            "checker.definition.operand_type",
        ),
        (
            "let x be Box; pred P: check(x) means x in x;",
            "checker.definition.operand_type",
        ),
        (
            "let x be Box; pred P: check(x) means x qua set = x;",
            "checker.definition.operand_type",
        ),
        (
            "let x be Box; pred P: check(x) means x.data qua Box = x;",
            "checker.definition.operand_type",
        ),
        (
            "let x be Box; pred P: check(x) means x.content = x;",
            "checker.definition.unknown",
        ),
        (
            "let x be Bag; pred P: check(x) means used(x);",
            "checker.definition.operand_type",
        ),
        (
            "let x be set; pred P: check(x) means used(x);",
            "checker.definition.operand_type",
        ),
        // A pending prefix name is still an unsupported inline predicate.
        (
            "let x be Box; pred P: check(x) means check(x);",
            CHECKER_REFUSAL,
        ),
        (
            "let x be Box; func F: field_of(x) -> set equals x.data;",
            CHECKER_REFUSAL,
        ),
    ] {
        assert_eq!(
            admit(&format!("{owner} {other} {guarded} definition {body} end;")).unwrap_err(),
            reason,
            "{body}"
        );
    }
    assert_eq!(
        admit(&format!(
            "{owner} definition let x be Box; pred P: check(x) means later(x.data) = x.keys; end;
            definition let A be set; func Later: later(A) -> set equals A; end;"
        ))
        .unwrap_err(),
        "checker.definition.unknown"
    );
    for claim in [
        "ex x being Box st x = x",
        "ex x being Box st x.data = x.data",
        "for a being Box holds ex x being Box st x = a",
    ] {
        admit(&format!("{owner} theorem Good: {claim};")).unwrap();
    }
    for claim in [
        "ex x being Box st x <> x",
        "ex x being Box st x.data in x.data",
        "for a being object holds ex x being Box st x = a",
        "for a being Bag holds ex x being Box st x = a",
    ] {
        assert_eq!(
            admit(&format!("{owner} {other} theorem Bad: {claim};")).unwrap_err(),
            "kernel.theorem.unproved",
            "{claim}"
        );
    }
    assert_eq!(
        admit(&format!(
            "{owner} {other} {guarded} theorem Bad: ex x being Bag st used(x);"
        ))
        .unwrap_err(),
        "checker.definition.operand_type"
    );
    for claim in [
        "ex x being Box st x.data(x) = x",
        "for x being Box holds x.data(x) = x",
        "for x being Box holds x.data.keys = x.data",
    ] {
        assert_eq!(
            admit(&format!("{owner} theorem Bad: {claim};")).unwrap_err(),
            CHECKER_REFUSAL
        );
    }

    let claim = format!(
        "{owner} definition let X be object; let A be set;
        pred Inside: inside(X,A) means X in A; end;
        theorem Use: for x being Box holds inside(x,x.data) iff x in"
    );
    admit(&format!("{claim} x.data by Inside;")).unwrap();
    for bad in ["x.data;", "x.keys by Inside;"] {
        assert_eq!(
            admit(&format!("{claim} {bad}")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
}

#[test]
fn definition_structure_existential_binders() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{And, App, Exists, Implies, Member, Select, True, Var},
    };
    let prefix = "definition struct Box where field data -> set; field keys -> set; end; end;
        definition let S be Box; assume S.keys in S.data;
          pred Used: used(S) means S = S; end;
        definition let a be object; pred Client: client(a) means ex x,y being Box st";
    let text = format!("{prefix} y.keys in y.data implies (used(y) & a in x.keys); end;");
    let output = local_source_frontend("syntax", &text);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence = source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    let [(True, Exists(x, outer))] = sequence.items()[2].cases.as_slice() else {
        panic!("outer existential")
    };
    let And(gx, inner) = outer.as_ref() else {
        panic!("outer guard")
    };
    let Exists(y, body) = inner.as_ref() else {
        panic!("inner existential")
    };
    let And(gy, body) = body.as_ref() else {
        panic!("inner guard")
    };
    assert_ne!(x, y);
    assert_ne!(*x, 0);
    assert_ne!(*y, 0);
    assert_eq!(**gx, App(0, vec![Var(*x)]));
    assert_eq!(**gy, App(0, vec![Var(*y)]));
    let field = |v, i| Select(0, vec![], i, Var(v).into()).into();
    assert_eq!(
        **body,
        Implies(
            Member(field(*y, 1), field(*y, 0)).into(),
            And(
                App(1, vec![Var(*y)]).into(),
                Member(Var(0).into(), field(*x, 1)).into()
            )
            .into(),
        )
    );
    let ids = sequence
        .items()
        .iter()
        .map(|row| row.symbol.clone())
        .collect::<Vec<_>>();
    for _ in 0..2 {
        assert_eq!(
            check_source_definitions(&source, symbols.env(), &VerifierPolicy::development())
                .unwrap(),
            ids
        );
    }
    for body in [
        "used(y)",
        "x.keys in x.data implies used(y)",
        "y.keys in y.data & used(y)",
    ] {
        assert_eq!(
            admit(&format!("{prefix} {body}; end;")).unwrap_err(),
            "kernel.definition.application_guard",
            "{body}"
        );
    }
}

#[test]
fn definition_structure_constructor_terms() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{All, Constructor, Eq, Select, True, Var},
    };
    let owner =
        "definition struct PairBox where field first -> set; field second -> set; end; end;";
    let pair = "PairBox(second: b, first: a)";
    let text = format!("{owner} theorem Get: for a,b being set holds {pair}.first = a;");
    let output = local_source_frontend("syntax", &text);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence = source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    let [(True, All(a, body))] = sequence.items()[1].cases.as_slice() else {
        panic!("first binder")
    };
    let All(b, claim) = body.as_ref() else {
        panic!("second binder")
    };
    assert_ne!(a, b);
    assert_eq!(
        **claim,
        Eq(
            Select(
                0,
                vec![],
                0,
                Constructor(0, vec![], vec![Var(*a), Var(*b)]).into()
            )
            .into(),
            Var(*a).into()
        )
    );
    let ids = sequence
        .items()
        .iter()
        .map(|i| i.symbol.clone())
        .collect::<Vec<_>>();
    for _ in 0..2 {
        assert_eq!(
            check_source_definitions(&source, symbols.env(), &VerifierPolicy::development())
                .unwrap(),
            ids
        );
    }

    let other = owner.replace("PairBox", "Other");
    let prefix = format!("{owner} {other} theorem Test: for a,b being set holds");
    for claim in [
        format!("{pair}.second = b"),
        format!("{pair} = PairBox(first: a, second: b)"),
        format!("ex x being PairBox st x = {pair} & x.second = b"),
        format!("ex z being set st z = a & PairBox(first: z, second: b) = {pair}"),
    ] {
        admit(&format!("{prefix} {claim};")).unwrap();
    }
    for claim in [
        format!("{pair}.first = b"),
        format!("ex x being Other st x = {pair}"),
        format!("{pair} <> Other(first: a, second: b)"),
        "for x being PairBox holds x = PairBox(first: x.first, second: x.second)".into(),
    ] {
        assert_eq!(
            admit(&format!("{prefix} {claim};")).unwrap_err(),
            "kernel.theorem.unproved",
            "{claim}"
        );
    }
    for claim in [
        "PairBox(first: a).first = a",
        "PairBox(first: a, first: b, second: b).first = a",
        "PairBox(first: a, second: b, extra: a).first = a",
        "for core being set holds core.PairBox(first: a, second: b).first = a",
    ] {
        assert_eq!(
            admit(&format!("{prefix} {claim};")).unwrap_err(),
            CHECKER_REFUSAL,
            "{claim}"
        );
    }
    assert_eq!(
        admit(
            "definition func Value: value -> set equals {}; end;
            theorem Bad: for a being set holds value(first: a).first = a;"
        )
        .unwrap_err(),
        "checker.definition.unknown"
    );
    assert_eq!(
        admit(&format!(
            "{owner} definition func Bad: bad -> set equals
             PairBox(first: {{}}, second: bad).first; end;"
        ))
        .unwrap_err(),
        "checker.definition.circular"
    );
}

#[test]
fn definition_structure_constructor_guards() {
    let defs = "definition struct Box where field data -> set; field keys -> set; end; end;
        definition struct Bag where field data -> set; field keys -> set; end; end;
        definition let S be Box; assume S.keys in S.data; pred Used: used(S) means S = S; end;
        definition let A,B be set; assume A in B; func F: guarded(A,B) -> set equals B; end;";
    let prefix = format!("{defs} theorem Test: for a,b being set holds");
    for claim in [
        "for x being object holds Box(keys: a, data: x).keys = a",
        "for x being Bag holds Box(keys: a, data: x).keys = a",
        "a in Box(keys: a, data: b)",
        "used(Bag(keys: a, data: b))",
    ] {
        assert_eq!(
            admit(&format!("{prefix} {claim};")).unwrap_err(),
            "checker.definition.operand_type",
            "{claim}"
        );
    }
    for (premise, claim) in [
        (
            "a in b",
            "used(Box(keys: a, data: b)) iff used(Box(data: b, keys: a))",
        ),
        (
            "Box(keys: a, data: b).keys in b",
            "Box(keys: a, data: guarded(a,b)).keys = a",
        ),
    ] {
        admit(&format!("{prefix} {premise} implies ({claim});")).unwrap();
        assert_eq!(
            admit(&format!("{prefix} {claim};")).unwrap_err(),
            "kernel.definition.application_guard",
            "{claim}"
        );
    }
    assert_eq!(
        admit(&format!(
            "{prefix} b in a implies used(Box(keys: a, data: b));"
        ))
        .unwrap_err(),
        "kernel.definition.application_guard"
    );
}

#[test]
fn definition_prefix_predicate_preserves_subset() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{All, Implies, Member, True, Var},
        DefinitionRole,
    };

    let subset = "definition
        let A, B be set;
        pred FolSubsetDef: fol_subset(A, B) means
            for x being object st x in A holds x in B;
        end;";
    let output = local_source_frontend("syntax", subset);
    let (source, symbols) = resolve_local(&output).unwrap();
    let env = symbols.env();
    let sequence = source_sequent::check_source_definitions(&source, env).unwrap();
    let [item] = sequence.items() else {
        panic!("expected one definition")
    };
    assert_eq!(&item.symbol, env.symbols().iter().next().unwrap().symbol());
    assert_eq!(item.kind, DefinitionRole::Predicate);
    assert_eq!(item.parameters, [True, True]);
    let [(True, All(x, body))] = item.cases.as_slice() else {
        panic!("expected universal definition")
    };
    assert!(*x > 1);
    let Implies(guard, consequent) = body.as_ref() else {
        panic!("expected membership implication")
    };
    assert_eq!(**guard, Member(Var(*x).into(), Var(0).into()));
    assert_eq!(**consequent, Member(Var(*x).into(), Var(1).into()));
    for _ in 0..2 {
        assert_eq!(
            check_source_definitions(&source, env, &VerifierPolicy::development()).unwrap(),
            std::slice::from_ref(&item.symbol)
        );
    }

    let claim = format!("{subset} theorem Client: for A,B being set holds");
    admit(&format!("{claim} fol_subset(A,A) by FolSubsetDef;")).unwrap();
    for bad in ["fol_subset(A,A);", "fol_subset(A,B) by FolSubsetDef;"] {
        assert_eq!(
            admit(&format!("{claim} {bad}")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
}

#[test]
fn definition_prefix_predicate_checks_actuals_and_guards() {
    let pred = "definition let x be object; let A,B be set;
        pred Diff: in_diff(x,A,B) means x in A & not x in B; end;";
    let claim = format!("{pred} theorem Client: for X,Y,Z being set holds");
    for call in ["in_diff(Z,X,Y)", "in_diff Z,X,Y", "in_diff (Z),X,Y"] {
        admit(&format!("{claim} {call} iff Z in X & not Z in Y by Diff;")).unwrap();
        assert_eq!(
            admit(&format!("{claim} {call} iff Z in Y & not Z in X by Diff;")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
    for (call, reason) in [
        ("in_diff(X,Y)", "checker.definition.unknown"),
        ("in_diff(X,Y,z)", "checker.definition.operand_type"),
    ] {
        assert_eq!(
            admit(&format!("{claim} for z being object holds {call} by Diff;")).unwrap_err(),
            reason
        );
    }

    let prior = "definition let A,B be set; assume A in B;
        pred Guarded: guarded_pair(A,B) means A <> B; end;";
    let client = "pred Client: swapped(X,Y) means guarded_pair(Y,X); end;";
    let start = format!("{prior} definition let X,Y be set;");
    admit(&format!("{start} assume Y in X; {client}")).unwrap();
    for guard in ["", "assume X in Y;"] {
        assert_eq!(
            admit(&format!("{start} {guard} {client}")).unwrap_err(),
            "kernel.definition.application_guard"
        );
    }
}

#[test]
fn definition_empty_enumeration_and_self_reference() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{App, EmptySet, Enumeration, True},
        DefinitionRole,
    };

    let zero = "definition\n  func FolZeroDef: fol_zero -> set equals {};\nend;\n";
    let output = local_source_frontend("syntax", zero);
    assert!(output.diagnostics.is_empty());
    let (source, symbols) = resolve_local(&output).unwrap();
    let env = symbols.env();
    let resolved = env
        .symbols()
        .iter()
        .find(|s| s.primary_spelling() == "fol_zero")
        .unwrap();
    let sequence = source_sequent::check_source_definitions(&source, env).unwrap();
    let [item] = sequence.items() else {
        panic!("expected one definition")
    };
    assert_eq!(&item.symbol, resolved.symbol());
    assert_eq!(item.kind, DefinitionRole::Functor);
    assert!(item.equals);
    assert_eq!(item.result_guard, True);
    assert_eq!(item.cases, [(True, EmptySet)]);
    let policy = VerifierPolicy::development();
    let admitted = check_source_definitions(&source, env, &policy).unwrap();
    assert_eq!(admitted, std::slice::from_ref(resolved.symbol()));
    assert_eq!(
        check_source_definitions(&source, env, &policy).unwrap(),
        admitted
    );

    let renamed = zero
        .replace("FolZeroDef", "BlankDef")
        .replace("fol_zero", "blank");
    let claim = format!("{renamed}theorem Value: blank = {{}}");
    admit(&format!("{claim} by BlankDef;")).unwrap();
    assert_eq!(
        admit(&format!("{claim};")).unwrap_err(),
        "kernel.theorem.unproved"
    );
    assert_eq!(
        admit(&zero.replace("{}", "fol_zero")).unwrap_err(),
        "checker.definition.circular"
    );

    let prefix =
        format!("{zero}definition func FolOneDef: fol_one -> set equals {{fol_zero}}; end;");
    let output = local_source_frontend("syntax", &prefix);
    assert!(output.diagnostics.is_empty());
    let (source, symbols) = resolve_local(&output).unwrap();
    let env = symbols.env();
    let sequence = source_sequent::check_source_definitions(&source, env).unwrap();
    let [first, one] = sequence.items() else {
        panic!("expected both definitions")
    };
    assert_eq!(first.cases, [(True, EmptySet)]);
    assert!(one.equals);
    assert_eq!(one.result_guard, True);
    assert_eq!(one.cases, [(True, Enumeration([App(0, vec![])].into()))]);
    let expected = ["fol_zero", "fol_one"].map(|name| {
        env.symbols()
            .iter()
            .find(|s| s.primary_spelling() == name)
            .unwrap()
            .symbol()
            .clone()
    });
    for _ in 0..2 {
        assert_eq!(
            check_source_definitions(&source, env, &policy).unwrap(),
            expected
        );
    }
}

#[test]
fn definition_enumeration_rebuilds_sets_after_substitution() {
    let definition = "definition let A,B be object;
        func Nest: pack_values(A,B) -> set equals {{A,B,A},A,B}; end;";
    let claim = "theorem Value: for X,Y being object holds pack_values(Y,X) = {X,Y,{X,Y}}";
    admit(&format!("{definition} {claim} by Nest;")).unwrap();
    admit(&format!(
        "{definition} theorem Same: for X being object holds pack_values(X,X) = {{X,{{X}}}} by Nest;"
    ))
    .unwrap();
    for bad in [
        format!("{claim};"),
        format!("{} by Nest;", claim.replace("{X,Y}", "{X}")),
    ] {
        assert_eq!(
            admit(&format!("{definition} {bad}")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
}

#[test]
fn definition_listed_membership_requires_an_admitted_value() {
    let prefix = "theorem Listed: for x,y being object holds";
    let listed = "x in {x} & y in {x,y,x} & {y,x} in {{x,y},{y}}";
    admit(&format!("{prefix} {listed};")).unwrap();
    for goal in ["x in {y}", "not x in {y}", "not x in {x,y}", "x in {{x}}"] {
        assert_eq!(
            admit(&format!("{prefix} {goal};")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
    let guarded = "definition let x,y be set; assume x <> y;
        func Guarded: guarded(x,y) -> set equals x; end;
        theorem Listed: for x,y being set holds x in {x,guarded(x,y)};";
    assert_eq!(
        admit(guarded).unwrap_err(),
        "kernel.definition.application_guard"
    );
}

#[test]
fn definition_common_values_require_both_cited_equations() {
    let defs = "definition let a,b be set;
        func Pack: pack(a,b) -> set equals {{a},{a,b}};
        func Copy: copy(a,b) -> set equals {{b,a,b},{b}}; end;";
    let direct = "theorem Form: for x,y being set holds pack(x,y) = {{x},{x,y}} by Pack;";
    admit(&format!("{defs} {direct}")).unwrap();
    for refusal in [
        format!("open {direct}"),
        direct.replace(
            "by Pack;",
            "proof let x,y be set; thus thesis by Pack; end;",
        ),
    ] {
        assert_eq!(
            admit(&format!("{defs} {refusal}")).unwrap_err(),
            CHECKER_REFUSAL
        );
    }
    let same = "theorem Same: for x,y being set holds pack(x,y) = copy(y,x) by Pack, Copy;";
    admit(&format!("{defs} {same}")).unwrap();
    for bad in [
        same.replace("Pack, ", ""),
        same.replace(", Copy", ""),
        same.replace("copy(y,x)", "copy(x,y)"),
        same.replace("pack(x,y) =", "pack(x,y) <>")
            .replace("copy(y,x)", "copy(x,y)"),
    ] {
        assert_eq!(
            admit(&format!("{defs} {bad}")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
}

#[test]
fn definition_membership_transport_is_local() {
    let pair = "definition let x, y be set;
        func FolPairDef: fol_pair(x, y) -> set equals {{x}, {x, y}}; end;";
    let transfer = "theorem Transfer: for R, i, x being set st fol_pair(i, x) in R
        holds {{i}, {i, x}} in R by FolPairDef;";
    let input = format!("{pair} {transfer}");
    let output = local_source_frontend("relations", &input);
    assert!(output.diagnostics.is_empty());
    let (arena, symbols) = resolve_local(&output).unwrap();
    let replay = || check_source_definitions(&arena, symbols.env(), &VerifierPolicy::development());
    let checked = replay().unwrap();
    assert_eq!(checked.len(), 2);
    assert_eq!(replay().unwrap(), checked);

    let explicit = "theorem Move: for R,i,x being set st {x} = {i} & {x} in R holds {i} in R;";
    admit(explicit).unwrap();
    admit(&explicit.replace("{x} = {i}", "{i} = {x}")).unwrap();
    let block = "theorem Move: for R,i,x being set st {x} = {i} holds
        ({x} in R implies ex a being object st a in R)
        proof
          let R,i,x be set;
          assume Same: {x} = {i};
          assume Old: {x} in R;
          take {i};
          thus thesis by Same, Old;
        end;";
    admit(block).unwrap();
    let container = "theorem Container: for R,i,x being set st R in fol_pair(i,x)
        holds R in {{i},{i,x}} by FolPairDef;";
    admit(&format!("{pair} {container}")).unwrap();
    for bad in [
        block.replace("by Same, Old", "by Old"),
        block.replace("by Same, Old", "by Same"),
        transfer.replace(" by FolPairDef", ""),
        transfer.replace("{{i},", "{{x},"),
        container.replace(" by FolPairDef", ""),
        explicit.replace("{x} = {i} & ", ""),
        explicit.replace("{x} in R", "{x} in i"),
        explicit.replace("{x} = ", "{x} <> "),
        explicit.replace("{x} = {i}", "({x} = {i} or x = R)"),
        explicit.replace("{x} = {i}", "(ex j being set st {x} = {j})"),
    ] {
        assert_eq!(
            admit(&format!("{pair} {bad}")).unwrap_err(),
            "kernel.theorem.unproved",
            "{bad}"
        );
    }
    let guarded = input.replace("func FolPairDef", "assume x <> y; func FolPairDef");
    assert_eq!(
        admit(&guarded).unwrap_err(),
        "kernel.definition.application_guard"
    );
}

#[test]
fn definition_membership_transport_between_applications() {
    let source = relations()
        + "\ndefinition let x,y be set;
        func FolPairDef: fol_pair(x,y) -> set equals {{x},{x,y}}; end;";
    let check = |claim: &str| admit(&format!("{source}\n{claim}"));
    let equal = "theorem Transfer: for R, i, x being set st fol_pair(i, x) = ordered_pair(i, x) &
        fol_pair(i, x) in R holds ordered_pair(i, x) in R";
    let laws = "by FolPairDef, OrderedPairDef, UnorderedPairDef;";
    check(&format!("{equal} {laws}")).unwrap();
    check(&format!("{equal};")).unwrap();
    let implicit = equal.replace("fol_pair(i, x) = ordered_pair(i, x) &", "");
    check(&format!("{implicit} {laws}")).unwrap();
    let cut = "theorem Cut: for R,m being set holds for p being object holds
        (p in set_intersection(R, cartesian_product(m, graph_range(R))) iff
         p in R & (ex i,x being set st i in m & p = fol_pair(i,x)))
        by SetIntersectionDef, CartesianProductDef, GraphRangeDef,
        FolPairDef, OrderedPairDef, UnorderedPairDef;";
    check(cut).unwrap();
    let changed = source.replace("{{x},{x,y}}", "{{y},{x,y}}");
    assert_eq!(
        admit(&format!("{changed} {cut}")).unwrap_err(),
        "kernel.theorem.unproved"
    );
    for bad in [
        format!("{implicit};"),
        format!("{equal};").replace("holds ordered_pair(i, x)", "holds ordered_pair(x, i)"),
        format!("{implicit} {laws}").replace("FolPairDef, ", ""),
        format!("{implicit} {laws}").replace("OrderedPairDef, ", ""),
        format!("{implicit} {laws}").replace(", UnorderedPairDef", ""),
        cut.replace("i in m", "x in m"),
        cut.replace("fol_pair(i,x)", "fol_pair(x,i)"),
        cut.replace("p in R & ", ""),
        cut.replace("GraphRangeDef,", ""),
        cut.replace("FolPairDef, ", ""),
        cut.replace(", UnorderedPairDef", ""),
        "theorem Guard: for R,i,x being set st fol_pair(i,x) in R holds
            ex a being object st ordered_pair(a,x) in R & a in R
            by FolPairDef, OrderedPairDef, UnorderedPairDef;"
            .to_owned(),
    ] {
        assert_eq!(check(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_finite_pair_correspondence_requires_the_cited_pair_law() {
    // Use the original declarations locally, without importing the 2025 package.
    let mut source = String::new();
    for (file, label) in [
        ("relations", "UnorderedPairDef:"),
        ("relations", "OrderedPairDef:"),
        ("numeric", "NumericPairDef:"),
        ("finite", "FinitePairCorrespondence:"),
    ] {
        let path = finite_root().join(format!("foundation/src/{file}.miz"));
        let text = fs::read_to_string(path).unwrap();
        source.push_str(
            text.split("\n\n")
                .find(|block| block.contains(label))
                .unwrap(),
        );
        source.push('\n');
    }
    let claim = "theorem Correspond: for i,x being set holds (finite_pair_correspondence i,x)
        by FinitePairCorrespondence, NumericPairDef, OrderedPairDef, UnorderedPairDef;";
    let input = format!("{source}{claim}");
    let output = local_source_frontend("relations", &input);
    assert!(output.diagnostics.is_empty());
    let (arena, symbols) = resolve_local(&output).unwrap();
    let replay = || check_source_definitions(&arena, symbols.env(), &VerifierPolicy::development());
    let checked = replay().unwrap();
    assert_eq!(checked.len(), 5);
    assert_eq!(replay().unwrap(), checked);
    for bad in [
        input.replace("FinitePairCorrespondence, ", ""),
        input.replace("NumericPairDef, ", ""),
        input.replace("OrderedPairDef, ", ""),
        input.replace(", UnorderedPairDef", ""),
        input.replace("x = a or x = b", "x = a or x = a"),
        input.replace("{{a}, {a, b}}", "{{b}, {a, b}}"),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved");
    }
}

#[test]
fn definition_enumeration_checks_nested_dependencies_and_guards() {
    let partial = "definition let A,B be set; assume A <> B;
        func Guarded: guarded(A,B) -> set equals A; end;";
    let body = "func Wrap: wrap(A,B) -> set equals {A,{guarded(A,B)}}; end;";
    admit(&format!(
        "{partial} definition let A,B be set; assume A <> B; {body}"
    ))
    .unwrap();
    for (bindings, reason) in [
        ("let A,B be set;", "kernel.definition.application_guard"),
        ("let A,B be object;", "checker.definition.operand_type"),
    ] {
        assert_eq!(
            admit(&format!("{partial} definition {bindings} {body}")).unwrap_err(),
            reason
        );
    }
    for (name, reason) in [
        ("wrap", "checker.definition.circular"),
        ("later", "checker.definition.unknown"),
    ] {
        assert_eq!(
            admit(&format!(
                "definition let A,B be set; {}",
                body.replace("guarded", name)
            ))
            .unwrap_err(),
            reason
        );
    }
    assert_eq!(
        admit("definition func Loop: cycle -> set means it = {it}; existence; uniqueness; end;")
            .unwrap_err(),
        "kernel.definition.existence"
    );
}

#[test]
fn definition_functors_check_cycles_existence_uniqueness_and_result_types() {
    for (key, text) in [
        (
            "checker.definition.circular",
            "definition func FreshLoop: fresh_loop -> set equals fresh_loop; end;",
        ),
        (
            "checker.definition.circular",
            "definition let X be set; func Loop: self_value(X) -> set means it = self_value(X); end;",
        ),
        (
            "checker.definition.unknown",
            "definition func UnknownBody: early -> set equals later; end; definition func Later: later -> set equals later; end;",
        ),
        (
            "kernel.definition.existence",
            "definition let A be set; func NoValue: no_value(A) -> set means it <> it; existence; end;",
        ),
        (
            "kernel.definition.uniqueness",
            "definition let A, B be set; assume A <> B; func TwoValues: two_values(A,B) -> set means it = A or it = B; existence; uniqueness; end;",
        ),
        (
            "checker.definition.result_type",
            "definition let A be object; func WrongResult: wrong_result(A) -> set equals A; end;",
        ),
    ] {
        assert_eq!(admit(text).unwrap_err(), key, "{text}");
    }

    admit(
        "definition let A, B be set; func EarlierValue: earlier_value(A,B) -> set equals A; end;",
    )
    .unwrap();
}

// §§10.3.2, 16.6.1. The predicate alone gives no constructive description.
const EXISTENCE: &str = "kernel.definition.existence";
const UNIQUENESS: &str = "kernel.definition.uniqueness";
const WITNESSES: &str = "
    definition let a,b,r be set; pred Value: value(a,b,r) means r = a; end;
    theorem SomeValue: for a,b being set holds ex r being set st value(a,b,r)
    proof let a,b be set; take a; thus thesis by Value; end;
    theorem OnlyValue: for a,b,x,y being set st value(a,b,x) & value(a,b,y)
        holds x = y by Value;";

#[test]
fn definition_means_prior_proofs() {
    assert_eq!(admit(WITNESSES).unwrap().len(), 3);
    let source = format!(
        "{WITNESSES}
        definition let p,q be set;
          func Pick: pick(p,q) -> set means value(p,q,it);
          existence by SomeValue;
          uniqueness by OnlyValue;
        end;
        theorem Use: for a,b being set holds value(a,b,pick(a,b)) by Pick;"
    );
    let fixture = local_source_frontend("relations", &source);
    let (native, symbols) = resolve_local(&fixture).unwrap();
    let replay =
        || check_source_definitions(&native, symbols.env(), &VerifierPolicy::development());
    let accepted = replay().unwrap();
    assert_eq!(accepted.len(), 5);
    assert_eq!(replay().unwrap(), accepted);
    assert_eq!(
        admit(&source.replace("pick", "choose_value"))
            .unwrap()
            .len(),
        5
    );
    for (from, to, reason) in [
        ("take a", "take b", "kernel.theorem.unproved"),
        ("value(p,q,it)", "value(q,p,it)", EXISTENCE),
        ("value(p,q,it)", "value(p,p,it)", EXISTENCE),
        ("by SomeValue", "", EXISTENCE),
        ("by SomeValue", "by OnlyValue", EXISTENCE),
        ("uniqueness by OnlyValue;", "", UNIQUENESS),
        ("by OnlyValue", "by SomeValue", UNIQUENESS),
        ("by SomeValue", "by Pick", "checker.definition.citation"),
        ("by OnlyValue", "by Use", "checker.definition.citation"),
        (
            "by OnlyValue",
            "by Hidden.OnlyValue",
            "checker.definition.citation",
        ),
        (
            "uniqueness by OnlyValue",
            "existence by SomeValue",
            "checker.definition.suffix",
        ),
        (
            "existence by SomeValue;",
            "uniqueness; existence by SomeValue;",
            "checker.definition.suffix",
        ),
    ] {
        assert_eq!(
            admit(&source.replace(from, to)).unwrap_err(),
            reason,
            "{from} -> {to}"
        );
    }
    let next = "func Next: next_value(p,q) -> set means value(q,p,it);";
    for suffix in ["", "existence by SomeValue; uniqueness by OnlyValue;"] {
        let other = source.replace("by OnlyValue;", &format!("by OnlyValue; {next} {suffix}"));
        assert_eq!(admit(&other).unwrap_err(), EXISTENCE);
    }
}

#[test]
fn definition_means_scoped_blocks() {
    let source = format!(
        "{WITNESSES}
        definition let a,b be set;
          func Select: choose(a,b) -> set means value(a,b,it);
          existence proof take a; thus thesis by Value; end;
          uniqueness proof let u,v be set;
            assume Both: value(a,b,u) & value(a,b,v);
            thus thesis by Both, Value;
          end;
        end;"
    );
    admit(&source).unwrap();
    let invalid = "subset.source.unsupported_or_inconsistent";
    for (term, reason) in [
        ("b", EXISTENCE),
        ("choose(a,b)", "checker.definition.circular"),
        ("later(a,b)", "checker.definition.unknown"),
        ("u", "checker.definition.unknown"),
        ("a,b", invalid),
    ] {
        let bad = source.replace(
            "existence proof take a",
            &format!("existence proof take {term}"),
        );
        assert_eq!(admit(&bad).unwrap_err(), reason, "{term}");
    }
    for (from, to, reason) in [
        ("by Both, Value", "by Value", UNIQUENESS),
        ("value(a,b,v)", "value(a,b,u)", invalid),
        (
            "u,v be set",
            "u,v be object",
            "checker.definition.operand_type",
        ),
    ] {
        assert_eq!(
            admit(&source.replace(from, to)).unwrap_err(),
            reason,
            "{to}"
        );
    }
    let cycle = "definition let a,b be set;
        func First: first(a,b) -> set means it = a;
        existence proof take second(a,b); thus thesis; end;
        func Second: second(a,b) -> set equals first(a,b);
        end;";
    assert_eq!(admit(cycle).unwrap_err(), "checker.definition.unknown");
    let direct = "definition let a,b be set; func Id: identity(a,b) -> set means it = a;
        existence proof take a; thus thesis; end; uniqueness; end;";
    admit(direct).unwrap();
    assert_eq!(
        admit(&direct.replace("take a", "take b")).unwrap_err(),
        EXISTENCE
    );
    assert_eq!(
        admit(
            &direct
                .replace("it = a", "it = a or it = b")
                .replace("uniqueness;", "uniqueness proof thus thesis; end;")
        )
        .unwrap_err(),
        UNIQUENESS
    );
    let object = "definition let a be object;
        func Bad: bad(a) -> set means it = a;
        existence proof take a; thus thesis; end; end;";
    assert_eq!(
        admit(object).unwrap_err(),
        "checker.definition.operand_type"
    );
    let capture = "definition let a be set;
        func All: all_values(a) -> set means for x being set holds it = x;
        existence proof take a; thus thesis; end; end;";
    assert_eq!(admit(capture).unwrap_err(), EXISTENCE);
}

#[test]
fn definition_means_scoped_uniqueness_assumption() {
    use mizar_checker::source_sequent::{self, DefinitionStep as Step};
    let text = "definition let z be set;
        func IdDef: ident(z) -> set means it = z & (ex a,w being set st a = z & w = a);
        existence proof take z; thus thesis; end;
        uniqueness proof let x,y be set;
          Keep: (for s,t being set holds s = s) proof thus thesis; end;
          assume Both: (x = z & (ex b,w being set st b = z & w = b)) &
                       (y = z & (ex c,w being set st c = z & w = c));
          thus thesis by Both;
        end;
        func Later: later(z) -> set equals ident(z);
      end;
      theorem After: for z being set holds ident(z) = z by IdDef;";
    let output = local_source_frontend("relations", text);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence = source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    assert!(matches!(sequence.items()[0].correctness[1].as_deref(),
        Some([Step::Let, Step::Let, Step::Claim(..), Step::Assume, Step::Thus { citations, facts }])
        if citations.is_empty() && facts == &[1]));
    assert_eq!(admit(text).unwrap().len(), 3);
    let invalid = "subset.source.unsupported_or_inconsistent";
    let first = "(x = z & (ex b,w being set st b = z & w = b)) &";
    for (from, to) in [
        (first, ""),
        ("b = z", "b = x"),
        ("c = z", "c = c"),
        ("w = c", "w = w"),
        ("c,w being set", "c,w,u being set"),
        ("c,w being set", "c,w being object"),
        ("ex c,w being set st", "for c,w being set holds"),
        ("y = z", "x = z"),
    ] {
        assert_eq!(admit(&text.replace(from, to)).unwrap_err(), invalid, "{to}");
    }
    // The Keep claim's quantifiers may reuse the proof's let-bound names:
    // inside the claim, x and y denote the claim's own binders (shadowing),
    // so the definition is still admitted.
    let shadowed = text.replace(
        "for s,t being set holds s = s",
        "for x,y being set holds x = x",
    );
    assert_eq!(admit(&shadowed).unwrap().len(), 3);
    assert_eq!(
        admit(&text.replace(" by Both", "")).unwrap_err(),
        UNIQUENESS
    );
    let nonunique = text
        .replace("it = z", "it = it")
        .replace("x = z", "x = x")
        .replace("y = z", "y = y");
    assert_eq!(admit(&nonunique).unwrap_err(), UNIQUENESS);

    // EmptySet is outside the fallback. Identical antecedents still match.
    let exact = "definition let z be set; func Id: ident(z) -> set means it = z & {} = {};
        existence proof take z; thus thesis; end;
        uniqueness proof let x,y be set;
          assume Both: (x = z & {} = {}) & (y = z & {} = {});
          thus thesis by Both; end; end;";
    admit(exact).unwrap();

    let nested = text.replace(
        "for s,t being set holds s = s) proof",
        "(ex q being set st q = z) implies z = z) proof assume K: ex r being set st r = z;",
    );
    assert_eq!(admit(&nested).unwrap_err(), invalid);
    let escape = text
        .replace(
            "proof thus thesis; end;",
            "proof Inner: z = z proof thus thesis; end; thus thesis by Inner; end;",
        )
        .replace("by Both", "by Inner");
    assert_eq!(admit(&escape).unwrap_err(), "checker.definition.citation");
    let theorem = "theorem No: for z being set st (for a being set holds a = a)
        holds ex y being set st y = z
        proof let z be set; assume A: for b being set holds b = b; take z; thus thesis; end;";
    assert_eq!(admit(theorem).unwrap_err(), invalid);
}

#[test]
fn definition_means_reuses_expired_quantifier_names() {
    let text = "definition let z,w be set;
        func Choice: choice(z,w) -> set means it = z & (for a being set holds a = a);
        existence proof take z; thus thesis; end;
        uniqueness proof let p,q be set;
          assume Pair: (p = z & (for b being set holds b = b)) &
                       (q = z & (for c being set holds c = c));
          thus thesis by Pair;
        end;
      end;
      theorem UseChoice: for z,w being set holds choice(z,w) = z by Choice;";
    assert_eq!(admit(text).unwrap().len(), 2);
    let invalid = "subset.source.unsupported_or_inconsistent";
    // The inner quantifier binds a fresh z that shadows the live formal
    // inside its body: both occurrences denote the bound variable, so the
    // antecedents stay alpha-equivalent and the definition is admitted.
    let shadow = text.replace("for b being set holds b = b", "for z being set holds z = z");
    assert_eq!(admit(&shadow).unwrap().len(), 2);

    // The defining p expires before let p. Each sibling can bind its own b.
    let reuse = text
        .replace("for a being set holds a = a", "for p being set holds p = p")
        .replace("for c being set holds c = c", "for b being set holds b = b");
    assert_eq!(admit(&reuse).unwrap().len(), 2);
    for (guard, changed) in [("b = b)) &", "b = p)) &"), ("b = b));", "b = q));")] {
        assert_eq!(admit(&reuse.replace(guard, changed)).unwrap_err(), invalid);
    }
}

#[test]
fn definition_means_complete_guards() {
    let base = "definition let p,x be set; attr Same: x is p-same_as means x = p; end;
        registration let p be set; cluster HasSame: p-same_as set; existence by Same; end;";
    let guarded = format!(
        "{base}
        definition let z be set;
          func IdDef: ident(z) -> z-same_as set means for a being set holds a = a;
          existence proof take z; thus thesis by Same; end;
          uniqueness proof let x,y be set;
            assume Both: (x is z-same_as & (for b being set holds b = b)) &
                         (y is z-same_as & (for c being set holds c = c));
            thus thesis by Both, Same;
          end;
        end;"
    );
    admit(&guarded).unwrap();
    for guard in ["x is z-same_as & ", "y is z-same_as & "] {
        assert_eq!(
            admit(&guarded.replace(guard, "")).unwrap_err(),
            "subset.source.unsupported_or_inconsistent"
        );
    }
    // Here the result type alone determines the unique value.
    let source = format!(
        "{base} definition let a be set;
        func Single: single(a) -> a-same_as set means it = it;
        existence proof take a; thus thesis by Same; end;
        uniqueness by Same; end;"
    );
    admit(&source).unwrap();
    for (from, to, reason) in [
        ("take a", "take {}", EXISTENCE),
        ("thus thesis by Same", "thus thesis", EXISTENCE),
        ("uniqueness by Same", "uniqueness by HasSame", UNIQUENESS),
        ("-> a-same_as set", "-> set", UNIQUENESS),
    ] {
        assert_eq!(
            admit(&source.replace(from, to)).unwrap_err(),
            reason,
            "{to}"
        );
    }
    let dependent = format!(
        "{base}
        definition let p be set; mode SingleMode: Single of p is p-same_as set; end;
        definition let a,b be set;
          func Dep: dep(a,b) -> Single of a means it = a & it = it;
          existence proof take a; thus thesis by SingleMode, Same; end;
          uniqueness proof thus thesis; end;
        end;"
    );
    admit(&dependent).unwrap();
    assert_eq!(
        admit(&dependent.replace("Single of a", "Single of b")).unwrap_err(),
        EXISTENCE
    );

    let cited = "
        theorem ExistsHere: for p,q being set st p in q
          holds ex x being set st x = p & p in q
        proof let p,q be set; assume In: p in q; take p; thus thesis by In; end;
        theorem UniqueHere: for p,q being set st p in q
          holds for x,y being set st (x = p & p in q) & (y = p & p in q)
          holds x = y;
        definition let a,b be set; assume a in b;
          func Here: here(a,b) -> set means it = a & a in b;
          existence by ExistsHere; uniqueness by UniqueHere;
        end;";
    admit(cited).unwrap();
    for (from, to) in [("assume a in b;", ""), ("assume a in b;", "assume b in a;")] {
        assert_eq!(admit(&cited.replace(from, to)).unwrap_err(), EXISTENCE);
    }

    let guarded = format!(
        "{base}
        definition let a be set; let b be a-same_as set; let c be set;
          assume c = b;
          func Guarded: guarded(a,b,c) -> set equals a;
        end;
        definition let a be set; let b be a-same_as set; let c be set;
          assume c = b;
          func Wrap: wrap(a,b,c) -> set means it = guarded(a,b,c) & it = it;
          existence proof take guarded(a,b,c); thus thesis; end;
          uniqueness proof let u,v be set; thus thesis; end;
        end;"
    );
    admit(&guarded).unwrap();
    for (from, to) in [
        ("assume c = b;\n          func Wrap", "func Wrap"),
        (
            "b be a-same_as set; let c be set;\n          assume c = b;\n          func Wrap",
            "b,c be set; assume c = b; func Wrap",
        ),
        ("take guarded(a,b,c)", "take guarded(b,a,c)"),
    ] {
        assert_eq!(
            admit(&guarded.replace(from, to)).unwrap_err(),
            "kernel.definition.application_guard",
            "{to}"
        );
    }
}

#[test]
fn definition_means_conditional_proofs() {
    let source = "definition let a,b be set;
        func Split: split(a,b) -> set means a = it if a = b otherwise a = it;
        existence proof take a; thus thesis; end;
        uniqueness proof let u,v be set;
          assume Cases: ((a = b implies a = u) & (a <> b implies a = u)) &
                        ((a = b implies a = v) & (a <> b implies a = v));
          Both: a = u & a = v proof thus thesis by Cases; end;
          thus thesis by Both;
        end;
        end;";
    admit(source).unwrap();
    // Keep the second proof independent of the spelling of the changed first goal.
    let (prefix, _) = source.split_once("uniqueness").unwrap();
    let source = format!("{prefix} uniqueness proof thus thesis; end; end;");
    for (from, to, reason) in [
        ("otherwise a = it", "otherwise b = it", EXISTENCE),
        ("a = it if", "it <> it if", EXISTENCE),
        ("otherwise a = it", "otherwise it = it", UNIQUENESS),
        (
            "otherwise",
            ", it <> it if a = b otherwise",
            "kernel.definition.overlap",
        ),
    ] {
        assert_eq!(
            admit(&source.replace(from, to)).unwrap_err(),
            reason,
            "{to}"
        );
    }
}

#[test]
fn definition_conditional_branches_check_overlap_and_residual_guards() {
    let partial = "definition let A,B be set; assume A <> B & not A in B; func Partial: guarded(A,B) -> set equals A; end;";
    let branch = "definition let A,B be set; func Split: split(A,B) -> set equals A if A = B, A if A in B otherwise guarded(A,B); end;";
    let use_branch = "theorem Residual: for X,Y being set st X <> Y & not X in Y holds split(X,Y) = guarded(X,Y) by Split;";
    admit(&format!("{partial} {branch} {use_branch}")).unwrap();
    assert_eq!(
        admit(&format!(
            "{partial} {branch} {}",
            use_branch.replace("by Split", "by Partial")
        ))
        .unwrap_err(),
        "kernel.theorem.unproved"
    );
    for weak in [
        branch.replace("A in B", "B in A"),
        branch.replace("A = B", "A <> A"),
    ] {
        assert_eq!(
            admit(&format!("{partial} {weak}")).unwrap_err(),
            "kernel.definition.application_guard"
        );
    }
    admit(
        "definition let A, B be set; assume A <> B; func ResidualValue: residual_value(A,B) -> set equals A if A = B otherwise B; end;\n\
         definition let A, B be set; func CoherentOverlap: coherent_overlap(A,B) -> set equals A if A = B, B if B = A otherwise A; end;",
    )
    .unwrap();
    let implicit = "definition let A,B be set; func GuardedMeans: guarded_means(A,B) -> set means it = A if A = B otherwise it = B; existence; uniqueness; end;";
    admit(implicit).unwrap();
    for (replacement, reason) in [
        ("it <> it", "kernel.definition.existence"),
        ("it = it", "kernel.definition.uniqueness"),
    ] {
        assert_eq!(
            admit(&implicit.replace("it = B;", &format!("{replacement};"))).unwrap_err(),
            reason
        );
    }

    assert_eq!(
        admit("definition let A, B be set; func ConflictingOverlap: conflicting_overlap(A,B) -> set equals A if A = A, B if A = A otherwise A; end;")
            .unwrap_err(),
        "kernel.definition.overlap"
    );

    assert_eq!(
        admit("definition let A, B be set; func ConflictingMeans: conflicting_means(A,B) -> set means it = A if A = A, it = B if A = A otherwise it = A; existence; uniqueness; end;")
            .unwrap_err(),
        "kernel.definition.overlap"
    );
}

#[test]
fn definition_existential_introduction() {
    use mizar_checker::source_sequent::{self, DefinitionExpr as E, DefinitionStep as Step};
    let proof = "theorem Repeat: for A,x being set st {x} in A holds
        ex a being object st a in A & a = {x}
        proof
          let B,y be set;
          assume Row: {y} in B;
          take {y};
          thus thesis by Row;
        end;";
    let output = local_source_frontend("relations", proof);
    let (source, symbols) = resolve_local(&output).unwrap();
    let sequence = source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
    assert!(matches!(sequence.proof(0),
        Some([Step::Let, Step::Let, Step::Assume, Step::Take(E::Enumeration(_)), Step::Thus { citations, facts }])
        if citations.is_empty() && facts == &[0]));
    let replay =
        || check_source_definitions(&source, symbols.env(), &VerifierPolicy::development());
    let result = replay().unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(replay().unwrap(), result);
    for bad in [
        proof.replace("take {y}", "take y"),
        proof.replace("a = {x}", "a = x"),
        proof.replace("by Row", ""),
        "theorem Capture: for x being set holds ex a being set st for y being set holds a = y
         proof let y be set; take y; thus thesis; end;"
            .to_owned(),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_independent_existentials() {
    // Formal #85, proof-checks.sh, binders (EN §§9.9.3, 14.4.3, 16.5).
    let source = "definition
  let A be set;
  pred HitDef: hit(A) means ex x being set st x in A;
end;
definition
  let A be set;
  pred HasDef: has(A) means ex y being set st y in A;
end;
theorem Same: for A being set holds (hit(A) iff has(A)) by HitDef, HasDef;
";
    let output = local_source_frontend("relations", source);
    let (input, symbols) = resolve_local(&output).unwrap();
    let check =
        || check_source_definitions(&input, symbols.env(), &VerifierPolicy::release()).unwrap();
    let ids = check();
    assert_eq!(ids.len(), 3);
    assert_ne!(ids[0], ids[1]);
    assert_eq!(check(), ids);
    let body = "ex y being set st y in A";
    admit(&source.replace(body, "ex x being set st x in A")).unwrap();
    admit(&source.replace(body, "hit(A)")).unwrap();
    for bad in [
        source.replace(body, "not hit(A)"),
        source.replace("by HitDef, HasDef", "by HasDef"),
        source.replace(", HasDef;", ";"),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_nested_quantifier_scopes() {
    let source = "definition let a,b be set; pred Edge: edge(a,b) means a in b; end;
        definition let a,b be set; pred Other: other(a,b) means not a in b; end;
        definition let A,B be set; pred LeftDef: lhs(A,B) means
          A in B & ex x being set st x in A & (for i being set st i in x holds
            ex z being set st edge(i,z) & z in B); end;
        definition let A,B be set; pred RightDef: rhs(A,B) means
          A in B & ex y being set st y in A & (for j being set st j in y holds
            ex w being set st edge(j,w) & w in B); end;
        theorem Compare: for A,B being set holds (lhs(A,B) iff rhs(A,B)) by LeftDef, RightDef;";
    for bad in [
        source.replace("edge(j,w)", "edge(j,y)"),
        source.replace("edge(j,w)", "edge(w,j)"),
        source.replace("edge(j,w)", "other(j,w)"),
        source.replace("iff rhs(A,B)", "iff rhs(B,A)"),
        source.replace("ex w being set st", "for w being set holds"),
        source.replace("j in y", "j in A"),
        source.replace(", RightDef;", ";"),
        format!(
            "definition let x be set; attr Cold: x is cold means x <> x; end; {}",
            source.replace("w being set", "w being cold set")
        ),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
    admit(source).unwrap();
    admit(
        "theorem Reuse: for A being set st (ex x,y being set st x in y & y in A)
        holds ex u,v being set st u in v & v in A;",
    )
    .unwrap();
}

#[test]
fn definition_quantified_premises() {
    // Formal #90, comparison/imports.sh (EN §14.4).
    let widen = "theorem Widen: for A, B being set st (ex x being set st x in A)
        holds A = B or (ex y being set st y in A);";
    let both = "theorem Widen: for A, B being set st (ex x being set st x in A) & A in B
        holds A in B & (ex y being set st y in A);";
    let specialize = "theorem Specialize: for A, x being set st
        (for y being object holds not y in A) holds not x in A;";
    for source in [widen, both, specialize] {
        assert_eq!(admit(source).unwrap().len(), 1);
    }
    for bad in [
        widen.replace("y in A", "y in B"),
        both.replace("holds A in B", "holds B in A"),
        both.replace("y in A", "y in B"),
        specialize.replace("object holds", "object st y <> x holds"),
        specialize.replace("not x in A", "not A in x"),
        "theorem Escape: for A being set st (ex x being set st x in A)
          holds for y being set holds y in A;"
            .to_owned(),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_cited_theorems_require_a_checked_complete_instance() {
    let zero = "definition func Zero: void -> set equals {}; end;";
    let law = "theorem Empty: for x being set holds not x in void by Zero;";
    let proof = format!("{zero} {law}");
    let use_law = "theorem Again: for u being set holds not u in void by Empty;";
    for next in [use_law, "theorem At: not {void} in void by Empty;"] {
        let text = format!("{proof} {next}");
        let output = local_source_frontend("relations", &text);
        let (arena, symbols) = resolve_local(&output).unwrap();
        let check = || check_source_definitions(&arena, symbols.env(), &VerifierPolicy::release());
        let ids = check().unwrap();
        assert_eq!(ids.len(), 3);
        assert_eq!(check().unwrap(), ids);
        // True proposition, but the supplied evidence no longer proves it.
        assert_eq!(
            admit(&text.replace(" by Empty", "")).unwrap_err(),
            "kernel.theorem.unproved"
        );
        assert_eq!(
            admit(&text.replace(" by Zero", "")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
    // False for u = {}, since {} is an element of the singleton {{}}.
    let wrong = use_law.replace("in void", "in {void}");
    assert_eq!(
        admit(&format!("{proof} {wrong}")).unwrap_err(),
        "kernel.theorem.unproved"
    );
    assert_eq!(
        admit(&format!("{zero} {use_law} {law}")).unwrap_err(),
        "checker.definition.citation"
    );
    // A registration coherence row is not a citable source theorem.
    let registration = "definition let x be set;
        attr Warm: x is warm means x = x;
        attr Bright: x is bright means x = x; end;
        registration cluster Rule: warm -> bright for set; coherence by Bright; end;";
    assert_eq!(admit(registration).unwrap().len(), 3);
    assert_eq!(
        admit(&format!(
            "{registration} theorem Cite: for x being set holds x = x by Rule;"
        ))
        .unwrap()
        .len(),
        4
    );
    assert_eq!(
        admit(&format!(
            "{registration} theorem Again: for x being warm set holds x is bright by Rule;"
        ))
        .unwrap_err(),
        "kernel.theorem.unproved"
    );
}

#[test]
fn definition_whole_instances_match_ordered_terms_and_guards() {
    let goal = "theorem Instance: for A,B,x,y being set st
        (for a,b being set st a in A & b in B holds a = b or b in a)
        holds {x} in A & y in B implies {x} = y or y in {x};";
    assert_eq!(admit(goal).unwrap().len(), 1);
    let equality = "theorem Inst: for x,y being set st (for p being set holds p = y) holds x = y;";
    assert_eq!(admit(equality).unwrap().len(), 1);
    for bad in [
        goal.replace("{x} in A & ", ""),
        goal.replace("{x} in A", "{y} in A"),
        goal.replace("{x} = y", "{x} = x"),
        goal.replace("y in {x};", "y in x;"),
        goal.replace("a in A", "a in A & b in A"),
        "theorem Escape: for A being set st (for x being set holds ex y being set st x = y)
            holds ex y being set st for x being set holds x = y;"
            .into(),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_universal_membership_instances() {
    let step = "theorem Step: for i, m, h being set st
        (for p being object holds p in m iff p in i or p = i)
        holds h in m iff h in i or h = i;";
    let nested = "theorem Nested: for A, h being set st
        (for x being object holds (x in A iff (ex y being set st x in y & y in A)))
        holds h in A iff (ex z being set st h in z & z in A);";
    for source in [
        step.to_owned(),
        step.replace("h in m", "{h} in m")
            .replace("h in i", "{h} in i")
            .replace("h = i", "{h} = i"),
        nested.to_owned(),
    ] {
        let output = local_source_frontend("relations", &source);
        let (arena, symbols) = resolve_local(&output).unwrap();
        let check = || check_source_definitions(&arena, symbols.env(), &VerifierPolicy::release());
        let ids = check().unwrap();
        assert_eq!(ids.len(), 1);
        assert_eq!(check().unwrap(), ids);
    }
    for bad in [
        step.replace(" or h = i", ""),
        step.replace("h = i", "m = i"),
        step.replace("object holds", "object st p <> h holds"),
        step.replace("p in i", "p in h"),
        nested.replace("h in z", "z in z"),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_guarded_equality_at_an_established_key() {
    let graph = "definition func Zero: zero -> set equals {}; end;
        definition let R,i,x be set;
          pred Value: value(R,i,x) means {i,x} in R; end;
        definition let R,t be set;
          pred Graph: graph(R,t) means for i being set st i in t holds
            (ex x being set st (value R,i,x)) &
            (for x,y being set st (value R,i,x) & (value R,i,y) holds x = y); end;
        theorem Simple: for R,t,a,b,k being set st (graph R,t) & zero in t &
          (value R,zero,a) & (value R,zero,b) holds b = a by Graph;";
    for key in ["zero", "k", "{k}"] {
        let (defs, claim) = graph.split_once("theorem").unwrap();
        let good = format!("{defs}theorem{}", claim.replace("zero", key));
        assert_eq!(admit(&good).unwrap().len(), 4);
    }
    for bad in [
        graph.replace("zero in t &", ""),
        graph.replace("zero in t", "zero in R"),
        graph.replace(" & (value R,zero,b)", ""),
        graph
            .replace("zero in t", "zero in t & k in t")
            .replace("R,zero,b", "R,k,b"),
        graph.replace("R,zero,b", "t,zero,b"),
        graph.replace(" by Graph", ""),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
    // A valid consequence outside this search bound. Do not generate keys
    // recursively from compound membership subjects.
    let chain = "theorem Grow: for A,B,C,k being set st {k} in A &
        (for x being set st x in A holds {x,x} in B) &
        (for y being set st y in B holds {y,y} in C)
        holds {{{k},{k}},{{k},{k}}} in C;";
    assert_eq!(admit(chain).unwrap_err(), "kernel.theorem.unproved");
}

#[test]
fn definition_extensionality_requires_all_members() {
    let law = "theorem Equal: for A, B being set st
        (for x being object holds (x in A iff x in B)) holds A = B;";
    for source in [
        law.to_owned(),
        law.replace("A = B", "B = A"),
        law.replace("x in A iff x in B", "x in B iff x in A"),
    ] {
        let output = local_source_frontend("relations", &source);
        let (arena, symbols) = resolve_local(&output).unwrap();
        let check = || check_source_definitions(&arena, symbols.env(), &VerifierPolicy::release());
        let ids = check().unwrap();
        assert_eq!(ids.len(), 1);
        assert_eq!(check().unwrap(), ids);
    }
    for bad in [
        law.replace("iff", "implies"),
        law.replace("object holds", "object st x in A holds"),
        law.replace("x in B", "B in B"),
        law.replace("x in", "A in"),
        law.replace("for x being object holds", "ex x being object st"),
        law.replace("A, B", "A, B, C").replace("x in B", "x in C"),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_table_equality_from_coverage_totality_and_agreement() {
    let pair = "definition let i,x be set;
        func Pair: pair(i,x) -> set equals {{i},{i,x}}; end;";
    // The larger graph profile also requires functionality. Agreement of
    // every pair of rows already suffices here with coverage and totality.
    let graph = "definition let R,n be set;
        pred Graph: graph(R,n) means
          (for p being object st p in R holds ex i,x being set st i in n & p = pair(i,x)) &
          (for i being set st i in n holds ex x being set st pair(i,x) in R); end;";
    let table = "definition let R,T,n be set;
          pred Agree: agree(R,T,n) means for i being set st i in n holds
            for x,y being set st pair(i,x) in R & pair(i,y) in T holds x = y; end;
        theorem SameTable: for R,T,n being set st (graph R,n) & (graph T,n) &
          (agree R,T,n) holds ex Q being set st Q = T & R = Q
        proof
          let R,T,n be set;
          assume Input: (graph R,n) & (graph T,n) & (agree R,T,n);
          Members: (for p being object holds (p in R iff p in T))
          proof
            let p be object;
            thus thesis by Input, Graph, Agree;
          end;
          take T;
          thus thesis by Members;
        end;";
    let source = format!("{pair} {graph} {table}");
    assert_eq!(admit(&source).unwrap().len(), 4);
    for bad in [
        source.replace("i in n & p =", "p ="),
        source.replace("pair(i,x) in R);", "pair(i,x) in n);"),
        source.replace("pair(i,y) in T", "pair(i,y) in R"),
        source.replace("holds x = y", "holds i = y"),
        source.replace("by Members", "by Input"),
        source.replace("Input, Graph", "Input"),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
    let other = "definition let i,x be set;
        func Other: other(i,x) -> set equals {i,x}; end;";
    let transfer = "theorem Transfer: for i,x,y,R,T being set st
        (for a,b being set st pair(i,a) in R & pair(i,b) in T holds a = b) &
        pair(i,x) in R & pair(i,y) in T holds pair(i,x) in T;";
    let source = format!("{pair} {other} {transfer}");
    assert_eq!(admit(&source).unwrap().len(), 3);
    for bad in [
        source.replace("holds pair(i,x)", "holds other(i,x)"),
        source.replace("holds pair(i,x)", "holds pair(R,x)"),
        source.replace("pair(i,x) in R & ", ""),
        source.replace("pair(i,b) in T", "pair(i,b) in R"),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_graph_domain_and_uniqueness() {
    let domain = "theorem Domain: for m,n,i being set st
        (for x being set st x in n holds for z being object st z in x holds z in n) &
        (m in n or m = n) & i in m holds i in n;";
    let unique = "theorem Unique: for A,i,y,z being set st
        (for x being set st x in A holds for a,b being set st
            a in x & b in x holds a = b) &
        i in A & y in i & z in i holds y = z;";
    let total = "theorem Total: for A,i being set st
        (for x being set st x in A holds ex y being set st y in x) &
        i in A holds ex z being set st z in i;";
    admit(domain).unwrap();
    admit(total).unwrap();
    admit(unique).unwrap();
    for bad in [
        domain.replace("m = n", "i = n"),
        domain.replace("m in n or", "n in m or"),
        domain.replace("z in x", "z in n"),
        total.replace("i in A holds", "A in i holds"),
        total.replace("y in x", "y in A"),
        total.replace("z in i", "z in i & z in A"),
        unique.replace("i in A & ", ""),
        unique.replace("y in i & ", ""),
        unique.replace("z in i", "z in A"),
        unique.replace("a in x & b in x", "a in x & b in x & a in A"),
        unique.replace("y = z", "y = i"),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_graph_restriction() {
    // Formal #86 prefixcut with just the transitivity part of naturality.
    let prefix = "definition let x,y be set;
          func Pair: pair(x,y) -> set equals {{x},{x,y}}; end;
        definition let R,x,y be set;
          pred Row: row(R,x,y) means pair(x,y) in R; end;
        definition let R,A be set;
          pred Graph: graph(R,A) means
            (for p being object st p in R holds
              ex x,y being set st x in A & p = pair(x,y)) &
            (for x being set st x in A holds
              (ex y being set st row(R,x,y)) &
              (for y,z being set st row(R,x,y) & row(R,x,z) holds y = z)); end;
        definition let n be set;
          pred Closed: closed(n) means
            for x being set st x in n holds for i being object st i in x holds i in n; end;
        definition let R,n be set;
          pred Seq: seq(R,n) means graph(R,n) & closed(n); end;
        theorem Prefix: for R,n,m being set st seq(R,n) & closed(m) & (m in n or m = n)
          holds ex P being set st seq(P,m) &
            (for i,y being set st i in m holds (row(P,i,y) iff row(R,i,y)))
        proof let R,n,m be set;
          assume Input: seq(R,n) & closed(m) & (m in n or m = n);
          take set_intersection(R,cartesian_product(m,graph_range(R)));
          thus thesis by Input, Seq, Closed, Graph, Row, Pair, SetIntersectionDef,
            CartesianProductDef, GraphRangeDef, OrderedPairDef, UnorderedPairDef;
        end;";
    let base = relations();
    let output = local_source_frontend("relations", &format!("{base}{prefix}"));
    let (input, symbols) = resolve_local(&output).unwrap();
    let check = || check_source_definitions(&input, symbols.env(), &VerifierPolicy::release());
    let ids = check().unwrap();
    assert_eq!(ids.len(), 29);
    assert_eq!(check().unwrap(), ids);
    for bad in [
        prefix.replace("m in n or m = n", "m in n or n in m"),
        prefix.replace("cartesian_product(m,", "cartesian_product(n,"),
        prefix.replace("graph_range(R)", "graph_range(m)"),
        prefix.replace("st i in m holds (row", "holds (row"),
        prefix.replace("Input, Seq,", "Seq,"),
        prefix.replace("GraphRangeDef, ", ""),
        prefix.replace("Row, Pair,", "Row,"),
    ] {
        assert_eq!(
            admit(&format!("{base}{bad}")).unwrap_err(),
            "kernel.theorem.unproved",
            "{bad}"
        );
    }
}

#[test]
fn definition_existential_instances() {
    let source = "theorem Rename: for A,B being set st
        (ex p being object st p in A & p in B) holds
        ex q being object st q in A & q in B;";
    admit(source).unwrap();
    for bad in [
        source.replace("q in B", "B in B"),
        source.replace("p in B", "p in A"),
        source.replace("q in A", "q in {A}"),
        format!(
            "definition let x be set; attr Cold: x is cold means x <> x; end; {}",
            source.replace("q being object", "q being cold set")
        ),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

#[test]
fn definition_proof_let_shadowing() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{All, Var},
        DefinitionStep::{Claim, Let, Take, Thus},
    };
    use mizar_frontend::{lexing::LexingDiagnosticKind, orchestration::DiagnosticCode};
    use mizar_lexer::ScopeSkeletonDiagnosticCode;

    for name in ["x", "y"] {
        let text = format!(
            "theorem Outer: for a,b being set holds ex t being set st t = a
            proof let x,b be set;
              Inner: (for u being set holds ex t being set st t = u)
              proof let {name} be set; take {name}; thus thesis; end;
              take x; thus thesis;
            end;"
        );
        let output = local_source_frontend("relations", &text);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let (source, symbols) = resolve_local(&output).unwrap();
        let sequence = source_sequent::check_source_definitions(&source, symbols.env()).unwrap();
        let [(_, All(outer, _))] = sequence.items()[0].cases.as_slice() else {
            panic!("outer universal")
        };
        let [
            Let,
            Let,
            Claim(All(inner, _), child),
            Take(after),
            Thus { .. },
        ] = sequence.proof(0).unwrap()
        else {
            panic!("nested claim")
        };
        assert_ne!(outer, inner);
        assert!(matches!(child.as_slice(), [Let, Take(Var(v)), Thus { .. }] if v == inner));
        assert_eq!(after, &Var(*outer));
        admit(&text).unwrap();
        for bad in [
            text.replacen(&format!("take {name};"), "take b;", 1),
            text.replace("take x; thus thesis;\n", "take b; thus thesis;\n"),
        ] {
            assert_eq!(admit(&bad).unwrap_err(), "kernel.theorem.unproved");
        }
    }
    for duplicate in ["let x,x be set;", "let x be set; let x be set;"] {
        let text = format!(
            "theorem Dup: for a,b being set holds a = a proof {duplicate} thus thesis; end;"
        );
        let output = local_source_frontend("relations", &text);
        assert!(output.diagnostics.iter().any(|d| d.code
            == DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
                ScopeSkeletonDiagnosticCode::DuplicateBindingName
            ))));
    }
}

#[test]
fn definition_take_block() {
    let proof = "theorem Covered: for R being set holds
        (for i,x being set st ordered_pair(i,x) in R holds x in graph_range(R))
        proof
          let R be set;
          let i,x be set;
          assume Old: ordered_pair(i,x) in R;
          Key: (ex a being object st ordered_pair(a,x) in R)
          proof
            take i;
            thus thesis by Old;
          end;
          thus thesis by Key, GraphRangeDef;
        end;";
    let base = relations();
    let check = |text: &str| admit(&format!("{base}\n{text}"));
    assert_eq!(check(proof).unwrap().len(), 24);
    check(&proof.replace("Key", "Found").replace("Old", "Premise")).unwrap();
    for bad in [
        proof.replace("take i", "take x"),
        proof.replace("holds x in", "holds i in"),
        proof.replace("by Old", "by OrderedPairDef"),
        proof.replace(", GraphRangeDef", ""),
        proof.replace("Key, ", ""),
        proof
            .replace("take i", "take x")
            .replace("x in graph_range(R)", "x = x")
            .replace(" by Key, GraphRangeDef", ""),
    ] {
        assert_eq!(check(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
    for (bad, error) in [
        (
            proof.replace("by Old", "by Key"),
            "checker.definition.citation",
        ),
        (
            proof.replace("Key:", "Old:"),
            "checker.definition.duplicate_label",
        ),
        (
            proof.replace("take i", "take a"),
            "checker.definition.unknown",
        ),
        (
            proof.replace("Old: ordered_pair(i,x)", "Old: ordered_pair(x,i)"),
            CHECKER_REFUSAL,
        ),
        (proof.replace("thus thesis by Old;", ""), CHECKER_REFUSAL),
        (
            proof.replace("thus thesis by Key, GraphRangeDef;", ""),
            CHECKER_REFUSAL,
        ),
        (
            format!("{proof} theorem Leak: for z being set holds z = z by Key;"),
            "checker.definition.citation",
        ),
    ] {
        assert_eq!(check(&bad).unwrap_err(), error, "{bad}");
    }
}

#[test]
fn definition_take_obligations() {
    let proof = "theorem Ordered: for x,y being set st x in y holds ex a,b being set st a in b
        proof let x,y be set; assume Fact: x in y; take x,y; thus thesis by Fact; end;";
    admit(proof).unwrap();
    admit(&proof.replace("take x,y", "take x; take y")).unwrap();
    let guarded = "definition let x be set; attr Cold: x is cold means x <> x; end;
        theorem Guard: for x being set holds ex a being non cold set st a = x
        proof let x be set; take x; thus thesis by Cold; end;";
    admit(guarded).unwrap();
    assert_eq!(
        admit("theorem Other: for x being set holds x = x proof let x be set; thus thesis; end;")
            .unwrap_err(),
        CHECKER_REFUSAL
    );
    let scoped = "theorem Local: ex a being set st a = a proof
        Child: (for z being set st z in z holds z in z)
        proof let z be set; assume Hidden: z in z; thus thesis by Hidden; end;
        take {}; thus thesis; end;";
    admit(scoped).unwrap();
    for (bad, error) in [
        (
            scoped.replace("take {}", "take z"),
            "checker.definition.unknown",
        ),
        (
            scoped.replace("thus thesis;", "thus thesis by Hidden;"),
            "checker.definition.citation",
        ),
        (
            proof.replace("take x,y", "take y,x"),
            "kernel.theorem.unproved",
        ),
        (proof.replace("take x,y", "take x,y,x"), CHECKER_REFUSAL),
        (
            proof.replace("let x,y be set", "let x,y be object"),
            "checker.definition.operand_type",
        ),
        (
            guarded.replace("non cold", "cold"),
            "kernel.theorem.unproved",
        ),
        (guarded.replace(" by Cold", ""), "kernel.theorem.unproved"),
        (
            "theorem Bad: for x being object holds ex a being set st a = x
          proof let x be object; take x; thus thesis; end;"
                .to_owned(),
            "checker.definition.operand_type",
        ),
        (
            format!(
                "{} theorem Bad: for f being set holds ex a being object st f = f
          proof let f be set; take graph_value(f,f); thus thesis; end;",
                relations()
            ),
            "kernel.definition.application_guard",
        ),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), error, "{bad}");
    }
}

#[test]
fn definition_relation_guards_and_cited_laws() {
    let base = relations();
    let off = "theorem Off: for f being FunctionGraph holds for a being object st not a in graph_domain(f) holds graph_value(f,a) = empty_set by GraphValueDef;";
    let attr = "theorem Partial: for X,Y being set holds for f being PartialGraph of X,Y holds f is (X,Y)-partial_graph by PartialGraphMode;";
    admit(&format!("{base}\n{off}\n{attr}")).unwrap();
    for (client, reason) in [
        (
            INTERSECTION
                .replace("set_intersection", "set_union")
                .replace("SetIntersectionDef", "SetUnionDef"),
            "kernel.theorem.unproved",
        ),
        (
            INTERSECTION.replace("SetIntersectionDef", "SetUnionDef"),
            "kernel.theorem.unproved",
        ),
        (
            APPLICATION.replace("st a in graph_domain(f) ", ""),
            "kernel.theorem.unproved",
        ),
        (
            APPLICATION.replace(
                "ordered_pair(a,graph_value(f,a))",
                "ordered_pair(graph_value(f,a),a)",
            ),
            "kernel.theorem.unproved",
        ),
        (
            APPLICATION.replace("being FunctionGraph", "being RelationGraph"),
            "kernel.definition.application_guard",
        ),
        (off.replace("not ", ""), "kernel.theorem.unproved"),
        (
            attr.replace("is (X,Y)", "is (Y,X)"),
            "kernel.theorem.unproved",
        ),
    ] {
        assert_eq!(
            admit(&format!("{base}\n{client}")).unwrap_err(),
            reason,
            "{client}"
        );
    }
}

#[test]
fn definition_relation_dependencies_precede_admission() {
    let base = relations();
    for (from, to, reason) in [
        (
            "let f be FunctionGraph",
            "let f be RelationGraph",
            "kernel.definition.existence",
        ),
        (
            "ordered_pair(a,it) in f",
            "ordered_pair(it,a) in f",
            "kernel.definition.existence",
        ),
        (
            "x in A or x in B",
            "x in A or x in A",
            "kernel.definition.property",
        ),
        (
            "x in A & x in B",
            "x in A & x in it",
            "kernel.definition.existence",
        ),
        (
            "commutativity;",
            "commutativity; commutativity;",
            "resolver.DuplicateDeclaration",
        ),
        (
            "existence by EmptySetValueDef, RelationGraphDef;",
            "existence by EmptySetValueDef, SingleValuedDef;",
            "kernel.registration.witness",
        ),
        (
            "EmptySetValueDef, CartesianProductDef, OrderedPairDef,",
            "EmptySetValueDef, OrderedPairDef,",
            "kernel.registration.witness",
        ),
        (
            "PartialGraph of A,B is (A,B)-partial_graph set",
            "PartialGraph of A,B is (B,A)-partial_graph set",
            "kernel.mode.inhabitation",
        ),
        (
            "cluster FunctionGraphExists: relation_graph single_valued set;",
            "cluster FunctionGraphExists: relation_graph set;",
            "kernel.mode.inhabitation",
        ),
    ] {
        assert!(base.contains(from));
        assert_eq!(
            admit(&base.replacen(from, to, 1)).unwrap_err(),
            reason,
            "{from}"
        );
    }
}

#[test]
fn definition_formation_typing_and_inhabitation_are_separate() {
    let empty = "definition let x be set; attr NeverDef: x is impossible means x <> x; end;";
    admit(&format!(
        "{empty} theorem Vacuous: for y being impossible set holds y = y;"
    ))
    .unwrap();
    for (use_site, reason) in [
        (
            "theorem Bad: ex y being impossible set st y = y by NeverDef;",
            "kernel.theorem.unproved",
        ),
        (
            "definition let y be impossible set; func Id: identity(y) -> set equals y; end;",
            "kernel.definition.inhabitation",
        ),
        (
            "definition let y be set; func Bad: pick(y) -> impossible set equals y; end;",
            "kernel.definition.inhabitation",
        ),
        (
            "definition mode Impossible: Void is impossible set; end;",
            "kernel.mode.inhabitation",
        ),
        (
            "registration cluster FalseExists: impossible set; existence by NeverDef; end;",
            "kernel.registration.witness",
        ),
        (
            "definition mode BadMode: Bad is set; sethood; end;",
            "kernel.mode.set_bound",
        ),
    ] {
        assert_eq!(
            admit(&format!("{empty} {use_site}")).unwrap_err(),
            reason,
            "{use_site}"
        );
    }
    let singleton = "definition let A,x be set; attr SameDef: x is A-same_as means x = A; end;
    registration let A be set; cluster SameExists: A-same_as set; existence by SameDef; end;
    definition let A be set; mode SameMode: Same of A is A-same_as set; sethood; end;";
    admit(singleton).unwrap();
    admit(&format!("{singleton} definition let A be set; func Equal: same_value(A) -> A-same_as set equals A; end;")).unwrap();
    let exact = "theorem Carrier: for A,x being set holds x is A-same_as iff x in unordered_pair(A,A) by SameDef, UnorderedPairDef;";
    admit(&format!("{}\n{singleton} {exact}", relations())).unwrap();
    let bad_result =
        "definition let A be set; func Bad: unrelated(A) -> A-same_as set equals empty_set; end;";
    assert_eq!(
        admit(&format!("{}\n{singleton} {bad_result}", relations())).unwrap_err(),
        "kernel.definition.result_guard"
    );
    for term in ["{}", "{A}"] {
        assert_eq!(
            admit(&format!(
                "{singleton} {}",
                bad_result.replace("empty_set", term)
            ))
            .unwrap_err(),
            "kernel.definition.result_guard"
        );
    }
    let wrong =
        "theorem WrongCarrier: for A,x being set holds x is A-same_as iff x in A by SameDef;";
    assert_eq!(
        admit(&format!("{singleton} {wrong}")).unwrap_err(),
        "kernel.theorem.unproved"
    );
    let identity = "definition let A be set; func Identity: identity(A) -> set equals A; end;";
    admit(&format!(
        "{identity} theorem Id: for x being set holds identity(x) = x by Identity;"
    ))
    .unwrap();
    assert_eq!(
        admit(&format!(
            "{identity} theorem Id: for x being set holds identity(x) = x by computation(steps: 8);"
        ))
        .unwrap_err(),
        "checker.definition.executable"
    );
}

#[test]
fn definition_admission_requires_current_source_and_policy() {
    assert_eq!(
        admit("theorem Hidden: for core being set holds core core.in core iff core in core;")
            .unwrap_err(),
        "checker.definition.hidden_qualifier"
    );
    admit("theorem Visible: for A being set holds (for core being set holds core = core) & (A core.in A iff A in A);").unwrap();
    let text = relations();
    let output = local_source_frontend("relations", &text);
    let (source, symbols) = resolve_local(&output).unwrap();
    let policy = VerifierPolicy::development();
    let expected = check_source_definitions(&source, symbols.env(), &policy).unwrap();
    assert_eq!(
        expected,
        check_source_definitions(&source, symbols.env(), &policy).unwrap()
    );
    for unsupported in [
        policy.clone().with_checker_schema_version(2),
        policy.clone().with_kernel_evidence_formats([]),
    ] {
        assert_eq!(
            check_source_definitions(&source, symbols.env(), &unsupported).unwrap_err(),
            "proof.definition.policy"
        );
    }
    let raw = mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(
        output.ast.as_ref().unwrap(),
        source.module(),
    )
    .unwrap();
    assert_eq!(
        check_source_definitions(&raw, symbols.env(), &policy).unwrap_err(),
        "checker.definition.source"
    );
    let renamed = local_source_frontend(
        "relations",
        &text
            .replace("set_union", "join_sets")
            .replace("graph_domain", "dom_set")
            .replace("single_valued", "functional"),
    );
    let (other, other_symbols) = resolve_local(&renamed).unwrap();
    assert_eq!(
        check_source_definitions(&other, symbols.env(), &policy).unwrap_err(),
        "checker.definition.source"
    );
    assert_eq!(
        check_source_definitions(&other, other_symbols.env(), &policy)
            .unwrap()
            .len(),
        expected.len()
    );
    let recovered = local_source_frontend(
        "relations",
        "definition func Broken: broken -> set equals ; end;",
    );
    assert!(!recovered.diagnostics.is_empty());
    assert_eq!(
        resolve_local(&recovered).unwrap_err(),
        "invalid edition-bound frontend"
    );
    assert_eq!(
        admit(&format!("reserve a for set;\n{text}")).unwrap_err(),
        "checker.definition.context"
    );
}

#[test]
fn registration_signed_closure_requires_all_prior_static_premises() {
    let attributes = "definition let x be set;
        attr Warm: x is warm means x = x;
        attr Cold: x is cold means x <> x;
        attr Bright: x is bright means x = x;
        attr Dim: x is dim means x <> x;
        attr Lit: x is lit means x = x;
    end;";
    let rules = "registration
        cluster Split: warm non cold -> bright non dim for set; coherence by Bright, Dim;
        cluster Chain: bright non dim -> lit for set; coherence by Lit;
        cluster Back: lit -> warm for set; coherence by Warm;
    end;";
    let view = "theorem Use: for x being warm non cold set holds x qua lit set = x;";
    let source = format!("{attributes} {rules} {view}");
    assert_eq!(admit(&source).unwrap().len(), 9);
    for bad in [
        format!("{attributes} {view} {rules}"),
        source.replace("being warm non cold", "being warm"),
        source.replace("being warm non cold", "being non cold"),
        source.replace("being warm non cold", "being warm cold"),
        source.replace("being warm non cold", "being"),
        source.replace("bright non dim for", "bright for"),
        source.replace("dim for set", "dim for cold set"),
        source.replace("x qua lit", "x qua non lit"),
    ] {
        assert_eq!(
            admit(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
}

#[test]
fn registration_functorial_closure_matches_only_the_selected_guarded_result() {
    let defs = "definition let x be set;
        attr Warm: x is warm means x = x;
        attr Bright: x is bright means x = x;
        func Boxed: boxed(x) -> set equals x;
        func Other: other(x) -> set equals x;
    end;
    definition let p, x be set; attr Marked: x is p-marked means x = x; end;";
    let seed = "cluster Seed: boxed(p) -> warm for set; coherence by Warm;";
    let rules = format!(
        "registration let p be set;
        cluster OnWarm: boxed(p) -> bright p-marked for warm set; coherence by Bright, Marked;
        {seed} end;"
    );
    let view = "theorem Use: for x,y being set holds boxed(x) qua bright x-marked set = boxed(x);";
    let source = format!("{defs} {rules} {view}");
    assert_eq!(admit(&source).unwrap().len(), 8);
    let baseline =
        "registration let x be set; cluster WarmExists: warm set; existence by Warm; end;
        definition let x be set; func Base: base(x) -> warm set equals x; end;";
    let declared = format!(
        "{defs} {baseline} {} {}",
        rules.replace(seed, "").replace("boxed", "base"),
        view.replace("boxed", "base")
    );
    assert_eq!(admit(&declared).unwrap().len(), 9);
    for bad in [
        source.replace(seed, ""),
        source.replace("x-marked set", "y-marked set"),
        source.replace(
            "boxed(x) qua bright x-marked set = boxed(x)",
            "other(x) qua bright set = other(x)",
        ),
        source.replace(
            "boxed(x) qua bright x-marked set = boxed(x)",
            "x qua bright set = x",
        ),
        source.replace("boxed(p) -> warm", "other(p) -> warm"),
        source.replace(
            "= boxed(x);",
            "= boxed(x) & other(x) qua warm set = other(x);",
        ),
    ] {
        assert_eq!(
            admit(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
    assert_eq!(
        admit(&source.replace("bright means x = x", "bright means x <> x")).unwrap_err(),
        "kernel.theorem.unproved"
    );
}

#[test]
fn registration_local_conflict_preserves_both_signs_without_explosion() {
    let defs = "definition let x be set;
        attr Void: x is hollow means x <> x;
        attr Solid: x is solid means x = x;
        attr Other: x is other means x = x;
    end;";
    let rules = "registration
        cluster Positive: hollow -> solid for set; coherence by Solid;
        cluster Negative: hollow -> non solid for set; coherence by Void;
    end;";
    let view = "theorem Use: for x being hollow set holds x qua solid set = x qua non solid set & x qua hollow set = x qua set;";
    let source = format!("{defs} {rules} {view}");
    assert_eq!(admit(&source).unwrap().len(), 6);
    for bad in [
        source.replace("x qua set", "x qua other set"),
        source.replace("being hollow set holds", "being set st x is hollow holds"),
        source
            .replace(
                "x being hollow set holds",
                "x being hollow set holds for y being set holds",
            )
            .replace("x qua solid set", "y qua solid set")
            .replace("x qua non solid set", "y"),
    ] {
        assert_eq!(
            admit(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
    assert_eq!(
        admit(&format!("{defs} {rules} definition let x be solid non solid set; func Echo: echo(x) -> set equals x; end;")).unwrap_err(),
        "kernel.definition.inhabitation"
    );
}

#[test]
fn registration_signed_existence_only_inhabits_the_exact_type() {
    let attr = "definition let x be set; attr Cold: x is cold means x <> x; end;";
    let exists = "registration cluster NotCold: non cold set; existence by Cold; end;";
    let bind = "definition let x be non cold set; func Echo: echo(x) -> set equals x qua non cold set; end;";
    assert_eq!(admit(&format!("{attr} {exists} {bind}")).unwrap().len(), 3);
    for bad in [
        format!("{attr} {bind} {exists}"),
        format!("{attr} {exists} {}", bind.replace("be non cold", "be cold")),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), "kernel.definition.inhabitation");
    }
    assert_eq!(
        admit(&format!(
            "{attr} {exists} theorem Use: for y being set holds y qua non cold set = y;"
        ))
        .unwrap_err(),
        "checker.registration.unsupported_view"
    );
    assert_eq!(
        admit(&format!("{attr} {}", exists.replace("non cold", "cold"))).unwrap_err(),
        "kernel.registration.witness"
    );
}

#[test]
fn registration_activation_needs_current_proof_and_policy() {
    let source = "definition let x be set;
        attr Warm: x is warm means x = x;
        attr Bright: x is bright means x = x;
    end;
    registration cluster Rule: warm -> bright for set; coherence by Bright; end;
    theorem Use: for x being warm set holds x qua bright set = x;";
    let output = local_source_frontend("relations", source);
    let (native, symbols) = resolve_local(&output).unwrap();
    let policy = VerifierPolicy::development();
    let pending = mizar_checker::registration_resolution::RegistrationDatabase::from_symbol_env(
        symbols.env(),
        [],
    );
    assert_eq!(pending.pending().len(), 1);
    let sequence =
        mizar_checker::source_sequent::check_source_definitions(&native, symbols.env()).unwrap();
    assert_eq!(
        sequence.check_registration_views(&pending).unwrap_err(),
        "checker.registration.unsupported_view"
    );
    let accepted = check_source_definitions(&native, symbols.env(), &policy).unwrap();
    assert_eq!(accepted.len(), 4);
    assert_eq!(
        check_source_definitions(&native, symbols.env(), &policy).unwrap(),
        accepted
    );
    assert_eq!(
        check_source_definitions(
            &native,
            symbols.env(),
            &policy.with_checker_schema_version(2)
        )
        .unwrap_err(),
        "proof.definition.policy"
    );
    for (bad, reason) in [
        (
            source.replace(
                "registration cluster Rule: warm -> bright for set; coherence by Bright; end;",
                "theorem Rule: for x being warm set holds x is bright by Bright;",
            ),
            "checker.registration.unsupported_view",
        ),
        (
            source.replace("being warm set", "being object"),
            "checker.definition.operand_type",
        ),
        (
            source.replace("by Bright", "by Rule"),
            "checker.definition.citation",
        ),
        (
            source.replace("by Bright", "by Warm"),
            "kernel.theorem.unproved",
        ),
        (
            source.replace("-> bright", "-> bright non bright"),
            "kernel.theorem.unproved",
        ),
        (
            source.replace("bright set = x", "bright set <> x"),
            "kernel.theorem.unproved",
        ),
    ] {
        assert_eq!(admit(&bad).unwrap_err(), reason, "{bad}");
    }
}

// §§17.4.4, 17.7.1. The two signed facts must agree on p, even when
// their Attribute declarations also accept non-set objects.
#[test]
fn registration_joins_only_matching_signed_actuals() {
    let source = "definition let p be object; let x be set;
        attr Marked: x is p-marked means x = x; end;
    definition let p,q be object; let x be set;
        attr Barred: x is (p,q)-barred means x <> x; end;
    definition let q,x be set; attr Lit: x is q-lit means x = x; end;
    registration let p,q be set;
        cluster Join: p-marked non (p,q)-barred -> q-lit for set; coherence by Lit;
    end;
    theorem Use: for a,b being set holds
        for x being a-marked non (a,b)-barred set holds x qua b-lit set = x;";
    admit(source).unwrap();
    admit(&source.replace("p-marked non (p,q)-barred", "non (p,q)-barred p-marked")).unwrap();
    for bad in [
        source.replace("(a,b)-barred", "(b,a)-barred"),
        source.replace("(a,b)-barred", "(b,b)-barred"),
        source.replace("a-marked non", "non a-marked non"),
        source.replace("a-marked non", "non"),
        source.replace("a,b being set", "a being object holds for b being set"),
        format!(
            "definition struct Bag where field data -> set; end; end; {}",
            source.replace("a,b being set", "a being Bag holds for b being set")
        ),
        source.replace("b-lit set", "a-lit set"),
    ] {
        assert_eq!(
            admit(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
}

#[test]
fn registration_discovers_distinct_instances_without_scope_search() {
    let source = "definition let p,x be set;
        attr Seed: x is p-seed means x = x;
        attr Mid: x is p-mid means x = x;
        attr Lit: x is p-lit means x = x;
    end;
    registration let p be set;
        cluster Finish: p-mid -> p-lit for set; coherence by Lit;
        cluster Back: p-lit -> p-mid for set; coherence by Mid;
        cluster Start: p-seed -> p-mid for set; coherence by Mid;
    end;
    theorem Use: for a,b being set holds for x being a-seed b-seed set
        holds x qua a-lit b-lit set = x;";
    let fixture = local_source_frontend("relations", source);
    let (native, symbols) = resolve_local(&fixture).unwrap();
    let policy = VerifierPolicy::development();
    let accepted = check_source_definitions(&native, symbols.env(), &policy).unwrap();
    assert_eq!(
        check_source_definitions(&native, symbols.env(), &policy).unwrap(),
        accepted
    );
    for bad in [
        source.replace("a-seed b-seed", "a-seed"),
        source.replace("a-seed b-seed", ""),
        source
            .replace("let p be set;", "let p,q be set;")
            .replace("p-seed -> p-mid", "p-seed -> q-mid"),
        source.replace("b-lit set = x;", "b-lit set = x & b qua a-lit set = b;"),
    ] {
        assert_eq!(
            admit(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
}

#[test]
fn registration_requires_the_exact_dependent_mode() {
    let source = "definition let p be set;
        mode FamilyDef: Family of p is set;
        mode OtherDef: Other of p is set; end;
    definition let p,x be set; attr Lit: x is p-lit means x = x; end;
    definition let x be set; attr Warm: x is warm means x = x; end;
    registration let p be set;
        cluster Rule: warm -> p-lit for Family of p; coherence by Lit;
    end;
    theorem Use: for a,b being set holds for x being warm Family of a
        holds x = x qua a-lit Family of a;";
    admit(source).unwrap();
    let lit = source.replace("a-lit Family of a", "a-lit set");
    for bad in [
        lit.replace("warm Family of a", "warm Other of a"),
        lit.replace("warm Family of a", "warm Family of b"),
        lit.replace("warm Family of a", "warm set"),
        source.replace("a-lit Family of a", "b-lit set"),
        source.replace("a-lit Family of a", "a-lit Family of b"),
    ] {
        assert_eq!(
            admit(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
}

#[test]
fn registration_matches_selected_nested_applications() {
    let source = "definition let x be set;
        func Boxed: boxed(x) -> set equals x;
        func Other: other(x) -> set equals x; end;
    definition let x,y,z be set; func Pick: pick(x,y,z) -> set equals x; end;
    definition let p,x be set;
        attr Marked: x is p-marked means x = x;
        attr Lit: x is p-lit means x = x; end;
    registration let p,q be set;
        cluster Rule: pick(boxed(q),p,q) -> q-lit for p-marked set; coherence by Lit;
        cluster Seed: pick(boxed(q),p,q) -> p-marked for set; coherence by Marked;
    end;
    theorem Use: for a,b being set holds pick(boxed(b),a,b) qua b-lit set = pick(boxed(b),a,b);";
    admit(source).unwrap();
    for bad in [
        source.replace("boxed(b)", "other(b)"),
        source.replace("boxed(b),a,b", "boxed(b),a,a"),
        source.replace("for p-marked", "for q-marked"),
        source.replace("b-lit set", "a-lit set"),
        source.replace("pick(boxed(b),a,b)", "boxed(b)"),
    ] {
        assert_eq!(
            admit(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
}

#[test]
fn registration_keeps_the_subject_fresh_and_refuses_incomplete_matching() {
    let defs = "definition let p,x be set;
        attr Marked: x is p-marked means x = x;
        attr Same: x is p-same means x = p; end;";
    let rule = "registration let p be set;
        cluster Capture: p-marked -> p-same for set; coherence by Same; end;";
    assert_eq!(
        admit(&format!("{defs} {rule}")).unwrap_err(),
        "kernel.theorem.unproved"
    );
    assert_eq!(
        admit(&format!(
            "{defs} {}",
            rule.replace("p be set", "p be object")
        ))
        .unwrap_err(),
        "subset.source.unsupported_or_inconsistent"
    );
    let view = "theorem Use: for a,b,c,d,e,f,g,h,i being set holds
        for x being a-marked b-marked c-marked d-marked e-marked f-marked g-marked h-marked i-marked set
        holds x qua a-marked set = x;";
    admit(&format!("{defs} {view}")).unwrap();
    let wide = "registration let p,q,r,s be set;
        cluster Wide: p-marked q-marked r-marked s-marked -> s-marked for set; coherence by Marked; end;";
    assert_eq!(
        admit(&format!("{defs} {wide} {view}")).unwrap_err(),
        "checker.registration.incomplete"
    );
}
