use mizar_checker::typed_ast::{TypedArena, TypedNode, TypedNodeId};
use mizar_frontend::{
    lexical_env::{
        FrontendLexicalEnvironmentError as Failure, LexicalEnvironmentRequest,
        LexicalSummaryProvider, ResolvedImports,
    },
    orchestration::Frontend,
    parsing::MizarParserSeam,
    source::{FrontendSourceLoader, source_unit_from_loaded},
};
use mizar_proof::policy::VerifierPolicy;
use mizar_resolve::{
    resolved_ast::{SurfaceResolvedArena, builtin_tg_interface},
    symbols::source_theorem_module_original_inputs,
};
use mizar_session::{
    DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
    SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput, ToolchainInfo,
    WorkspaceRoot, hash_text, normalize_path,
};
use mizar_vc::{
    generator::generate_source_algorithm_postconditions,
    observation::ReturnSnapshot,
    vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
};
use serde_json::{Value, json};
use std::path::Path;

struct EmptyGraph;
impl LexicalSummaryProvider for EmptyGraph {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, Failure> {
        if !request.import_stubs.is_empty() {
            return Err(Failure::ProviderUnavailable {
                message: "unexpected import".into(),
            });
        }
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

fn configuration(policy: &VerifierPolicy) -> Result<Value, String> {
    let (_, foundation) = builtin_tg_interface().ok_or("missing foundation")?;
    Ok(
        json!({"policy":policy.policy_fingerprint().hash().to_lower_hex(),"profile":policy.profile_id(),
 "independent":policy.require_kernel_certificates(),"foundation":foundation.to_lower_hex(),"checker":policy.checker_schema_version()}),
    )
}

pub(super) fn object(root: &Path) -> Result<(Value, ReturnSnapshot), String> {
    let policy = VerifierPolicy::release();
    let path = root.join("src/identity.miz");
    let loader = DiskSourceLoader::new(root);
    let input = SourceInput {
        package_id: PackageId::new("formal"),
        module_path: ModulePath::new("identity"),
        normalized_path: normalize_path(root, &path).map_err(|e| format!("{e:?}"))?,
        edition: Edition::new("2026"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let ids = InMemorySessionIdAllocator::new();
    let (snapshot, _lease, mut loaded) = SnapshotRegistry::new()
        .load_snapshot(
            ids.next_request_id().map_err(|e| format!("{e:?}"))?,
            (
                WorkspaceRoot::new(root.to_string_lossy()),
                vec![],
                hash_text(include_str!("../../../../../Cargo.lock")),
                ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
                policy.policy_fingerprint().hash(),
            ),
            vec![(loader.clone(), input)],
        )
        .map_err(|e| format!("{e:?}"))?;
    let (source, _) = loaded.pop().ok_or("missing source")?;
    let (out, witness) = Frontend::new(
        FrontendSourceLoader::new(loader),
        EmptyGraph,
        MizarParserSeam,
    )
    .run_loaded_with_comment_metadata(source_unit_from_loaded(source.clone(), path), &source.text)
    .map_err(|e| format!("{e:?}"))?;
    let arena = SurfaceResolvedArena::lower_edition_bound_frontend(
        &out,
        Some(&out.source),
        witness.as_ref(),
    )?;
    let (_, symbols) = source_theorem_module_original_inputs(
        out.ast.as_ref().ok_or("missing syntax")?,
        arena.module(),
    )?
    .ok_or("missing symbols")?;
    let typed = TypedArena::try_new(
        Some(TypedNodeId::new(arena.arena().root().index())),
        arena
            .arena()
            .iter()
            .map(|(id, node)| {
                TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
                    .with_resolved_node(id)
                    .with_children(
                        node.children()
                            .iter()
                            .map(|c| TypedNodeId::new(c.index()))
                            .collect(),
                    )
            })
            .collect(),
    )
    .map_err(|e| e.to_string())?;
    let check =
        mizar_checker::type_checker::check_source_algorithm_types(&arena, &typed, &symbols)?;
    let core = mizar_core::elaborator::lower_source_algorithms(&check)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-return-v1");
    let vcs = generate_source_algorithm_postconditions(
        &core,
        snapshot.id,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-return-v1"),
    )?;
    let input = ReturnSnapshot::export(&core, &vcs, &generation, &source)?;
    let owner = input.owner();
    let envelope = input.handoff().canonical_evidence();
    let goal = envelope.final_goal();
    let premises:Vec<_>=envelope.formula_evidence().iter().map(|p|json!({
            "formula":p.formula_bytes(),"origin":format!("{:?}",p.source()),"provenance":p.provenance_id()
        })).collect();
    let binding = json!({
        "source":source.source_hash.to_lower_hex(),"snapshot":snapshot.id.fingerprint().to_lower_hex(),
        "module":source.module_path.as_str(),"package":source.package_id.as_str(),"imports":[],
        "owner":owner.local().as_str(),"declaration":owner.fqn().as_str(),
        "obligation":["AlgorithmPostcondition",0,"return",0],"scopes":["parameter/0","result","block/0"],
        "original":["=","result","parameter/0"],"return":["result","parameter/0"],
        "goal":{"sign":"positive","refutation":format!("{:?}",goal.polarity),"formula":goal.formula_bytes,
                "operands":["parameter/0","parameter/0"],"provenance":goal.provenance_id},
        "premises":premises,"dependencies":[["parameter/0","object"],["result","return/0"],["return/0","parameter/0"],["goal","ensures/0"],["goal","return/0"]],
        "config":configuration(&policy)?,"encoding":envelope.encoding_version(),"schema":envelope.schema_version(),
        "generation":generation.as_str(),"vc_schema":vcs.schema_version().as_str()
    });
    Ok((binding, input))
}
pub(super) fn reflexivity(binding: &Value, input: &ReturnSnapshot) -> Value {
    let ([(result, actual)], operands) = input.reflexivity();
    json!({"binding":binding,"applications":[
            {"rule":"return substitution","original":binding["original"],"simultaneous":[binding["return"]],"scope":"block/0","site":[0],"resolved":[result.index(),actual.index()]},
            {"rule":"equality reflexivity","actual":actual.index(),"operands":operands.map(|v|v.index()),"side_conditions":[["object",actual.index()]],"site":"goal"}],
            "support":"exact","logical_support":[],"dependencies":binding["dependencies"],
            "independent_evidence":"absent/unmeasured","admission_credit":false})
}

#[test]
fn x1_object_join() {
    let root = std::env::temp_dir().join(format!("mizar-x1-obj-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("src/identity.miz"),
        r#":: Syntax probe only; a contract is not a checked algorithm.
definition
  let a be object;
  algorithm lib_identity_probe(a) -> object
    ensures result = a
  do
    return a;
  end;
end;
"#,
    )
    .unwrap();
    let (binding, input) = object(&root).unwrap();
    let proposal = reflexivity(&binding, &input);
    assert_eq!(proposal["binding"], object(&root).unwrap().0);
    assert_eq!(proposal["binding"]["premises"].as_array().unwrap().len(), 1);
    assert_eq!(
        proposal["applications"][0]["simultaneous"],
        json!([["result", "parameter/0"]])
    );
    assert_eq!(
        proposal["applications"][1]["operands"],
        json!([
            proposal["applications"][1]["actual"],
            proposal["applications"][1]["actual"]
        ])
    );
    assert_eq!(proposal["logical_support"], json!([]));
    assert!(!input.provenance().is_empty());
    let trial = super::plan::inventory()
        .into_iter()
        .find(|t| t["mutation"] == "independent")
        .unwrap();
    let shortage = super::plan::observe(
        &trial,
        "W1",
        &binding,
        &json!({"outcome":"generated","candidate":proposal}),
        None,
        None,
    );
    assert_eq!(shortage["pass"], true);
    assert_eq!(shortage["complete"], false);
    assert_eq!(shortage["observed"]["admission_credit"], false);
    std::fs::remove_dir_all(root).unwrap();
}
fn load(
    root: &std::path::Path,
) -> Result<
    (
        mizar_resolve::imports::ModuleResolver,
        mizar_session::BuildSnapshotId,
    ),
    String,
> {
    use mizar_resolve::{
        imports::{LockedWorkspace, ModuleResolver},
        resolved_ast::ModuleId,
    };
    use mizar_session::{
        DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator,
        SnapshotRegistry, SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, hash_text,
        normalize_source_path,
    };
    let workspace = WorkspaceRoot::new(root.to_string_lossy());
    let locked = LockedWorkspace::read(&workspace, Some("formal"))?;
    let (_, package, _) = locked.members().next().ok_or("missing formal")?;
    let mut sources = Vec::new();
    for file in &package.files {
        let file = &file.source_relative_path;
        let path = root.join("src").join(file);
        sources.push((
            DiskSourceLoader::new(root),
            SourceInput {
                package_id: package.package_id.clone(),
                module_path: ModulePath::new(
                    file.strip_suffix(".miz")
                        .ok_or("invalid module")?
                        .replace('/', "."),
                ),
                normalized_path: normalize_source_path(root, &path).map_err(|e| e.to_string())?,
                edition: package.edition.clone(),
                origin: SourceOriginInput::Disk { path },
            },
        ));
    }
    let ids = InMemorySessionIdAllocator::new();
    let (snapshot, _lease, loaded) = SnapshotRegistry::new()
        .load_snapshot(
            ids.next_request_id().map_err(|e| format!("{e:?}"))?,
            (
                workspace.clone(),
                vec![],
                hash_text(
                    &std::fs::read_to_string(root.join("Cargo.lock")).map_err(|e| e.to_string())?,
                ),
                ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
                mizar_proof::policy::VerifierPolicy::release()
                    .policy_fingerprint()
                    .hash(),
            ),
            sources,
        )
        .map_err(|e| format!("{e:?}"))?;
    let name = if loaded.len() == 1 {
        "sample"
    } else {
        "tests.parsing.subsettrans.sequence_no_conflict"
    };
    let (source, input) = loaded
        .iter()
        .find(|(_, i)| i.module_path.as_str() == name)
        .ok_or("missing root")?;
    let entry = ModuleId::new(package.package_id.clone(), input.module_path.clone());
    let graph = ModuleResolver::load(
        &workspace,
        &entry,
        source.source_hash,
        snapshot.id,
        &ids,
        &Default::default(),
    )?;
    if graph.current_interface(snapshot.id).is_none() || graph.import_views().len() != loaded.len()
    {
        return Err("stale or incomplete graph".into());
    }
    for (s, i) in loaded {
        let (arena, _) = graph
            .source(&ModuleId::new(i.package_id, i.module_path))
            .ok_or("missing import")?;
        if arena
            .source_context()
            .is_none_or(|c| c.source_hash != s.source_hash)
        {
            return Err("source drift".into());
        }
    }
    Ok((graph, snapshot.id))
}

pub(super) fn inspect(root: &Path, graph: &str, native: bool) -> Result<Value, String> {
    if graph == "U" {
        let src = std::fs::read_to_string(
            root.join("src/tests/parsing/subsettrans/token_projection.miz"),
        )
        .map_err(|e| e.to_string())?;
        if !src.contains("Step: (token_code(z, s, k, B)") {
            return Err("missing pinned grammar site".into());
        }
        return Ok(
            json!({"U":{"grammar":"blocked","origin":"retained Formal #133 pinned grammar stop","source":hash_text(&src).to_lower_hex()},
            "phase":"pinned grammar","origin":"retained","verdict":"unreached","first_failure":"token_code(z, s, k, B)","selected":"unreached"}),
        );
    }
    if graph == "Obj" {
        let (binding, input) = object(root)?;
        return Ok(if native {
            json!({"phase":"AlgorithmPostcondition","verdict":"Open","first_failure":"unobserved: ordinary VC generation only","binding":binding})
        } else {
            json!({"Obj":binding,"provenance":input.provenance(),"handoff":format!("{:?}",input.handoff())})
        });
    }
    let (resolver, id) = load(root)?;
    let policy = VerifierPolicy::release();
    if native {
        let outcome = mizar_proof::status::check_staged_definitions(&resolver, id, &policy, &[]);
        return Ok(match outcome {
            Ok(views) => {
                json!({"phase":"complete prefix and registration views","verdict":"accept","registration_views":views.len(),"first_failure":"none"})
            }
            Err(e) => {
                json!({"phase":"native definition replay","verdict":"refuse","first_failure":e,"failed_slot":"unobserved: not exposed by native"})
            }
        });
    }
    let sequence = mizar_checker::source_sequent::check_imported_definitions(&resolver)?;
    let mut imports = vec![];
    let mut sources = vec![];
    for view in resolver.import_views() {
        let path = view.module().path().as_str();
        sources.push((path, view.source_hash().to_lower_hex()));
        for edge in view.resolution().resolved() {
            imports.push((path, edge.target().path().as_str()));
        }
    }
    let mut result = json!({"prefix":sequence.items().iter().map(|i|i.symbol.local().as_str()).collect::<Vec<_>>()});
    let targets: &[&str] = match graph.split('-').next() {
        Some("presence") => &["H"],
        Some("natural" | "omit") => &["T"],
        Some("key") => &["R"],
        _ => &["H", "T", "R"],
    };
    for target in targets {
        let mut binding = super::theorems::export(&sequence, target)?;
        binding["config"] = configuration(&policy)?;
        binding["config"]["encoding"] = json!("X1 checked DefinitionExpr v1");
        binding["snapshot"] = json!(id.fingerprint().to_lower_hex());
        binding["sources"] = json!(sources);
        binding["imports"] = json!(imports);
        binding["module"] = json!(resolver.entry().path().as_str());
        binding["interface"] = json!(
            resolver
                .current_interface(id)
                .ok_or("stale interface")?
                .to_lower_hex()
        );
        result[*target] = binding;
    }
    Ok(result)
}
