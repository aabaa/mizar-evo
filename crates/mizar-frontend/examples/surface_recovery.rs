//! Inspect one dependency-free file under a package's src directory.
//! Run `cargo run --frozen -p mizar-frontend --example surface_recovery --`
//! with `FILE`, `FILE START..END`, or `BEFORE START..END AFTER START..END`.
//! Start with FILE to find diagnostic and item ranges. Ranges are half-open
//! original UTF-8 bytes. @line:column is one-based in the loaded text.
//! Indentation follows SurfaceAst children. A star marks overlap with the
//! selection, including both touching boundaries for a point.
//! Prefix the arguments with `--algorithm` to follow each matching declaration
//! through its header, clauses and body. Pass a printed parameter, result,
//! clause or end range back with the same file to find its owner. This only
//! describes syntax, including omitted bodies and recovery gaps. It makes
//! no execution, termination or external eligibility decisions.
//! The syntax outline shows each branch's statement list. Select a jump
//! to see its parents and immediate siblings in source order. From the
//! workspace root try `--algorithm crates/mizar-frontend/examples/surface_recovery/src/tide.miz 287..293`
//! for break, 439..448 for continue, 578..590 for return or 710..733 for fail.
//! Use 287..733 for all four. Statements after jumps illustrate source
//! navigation only. No CFG or reachability is inferred.
//!
//! Use `--registration crates/mizar-frontend/examples/surface_recovery/src/shoal.miz 433..469`
//! to select the proof under Harbor. Try 215..237 for the parameter guard,
//! or omit the range to list registration blocks and definition-local items.
//! Select a guard, condition or proof to see its path in original bytes.
//! Parameters belong to the block. No item-to-parameter links are assumed.
//! The source ID is local to each inspection. No registration is inferred,
//! activated or checked, and a condition alone does not imply a proof.
//!
//! Use `--bounds crates/mizar-frontend/examples/surface_recovery/src/catch.miz 210..231`
//! to find the first generator and its written type. Try 228..231 for the
//! type argument alone. Each matching item shows its quantifiers, generators
//! and types in source order. Paths follow syntax parents only. A declaration
//! is an identifier directly in a variable segment. No name resolution, set
//! bound inference or proof checking takes place.
//!
//! For example, save the following line as src/crest.miz (UTF-8 without BOM)
//! and try `--algorithm src/crest.miz 41..42` to select the formal Q.
//! ```text
//! definition let P,Q be set; algorithm f(P,Q) -> set requires P = Q do return Q; end; end;
//! ```
//!
//! For a local pair, save these lines in src/inlet.miz and separately write
//! src/revision.miz with X = X after implies in place of the two commas.
//! ```text
//! reserve X for set;
//! theorem Fold: (X = X or X = X) & X = X implies , ,;
//! theorem Harbor: X = X;
//! ```
//! With LF and no BOM, try `src/inlet.miz 43..44` for the X after "or",
//! then `src/inlet.miz 66..69 src/revision.miz 66..71` for the repair.
//! Each side stands alone. No matching, type checking or proof checking.

use mizar_frontend::lexical_env::{
    FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
    ResolvedImports,
};
use mizar_frontend::orchestration::{DiagnosticLocation, Frontend};
use mizar_frontend::parsing::MizarParserSeam;
use mizar_frontend::source::{FrontendSourceLoader, source_unit_from_loaded};
use mizar_session::{
    DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
    SessionIdAllocator, SnapshotRegistry, SourceAnchor, SourceInput, SourceOriginInput,
    SourceRange, TextRange, ToolchainInfo, WorkspaceRoot, hash_text, normalize_path,
    normalize_source_text,
};
use mizar_syntax::SyntaxKind as K;
use std::error::Error;
use std::ops::Range;
use std::path::Path;

#[path = "surface_recovery/algorithm.rs"]
mod algorithm;

struct NoDependencies;

impl LexicalSummaryProvider for NoDependencies {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        if !request.import_stubs.is_empty() {
            return Err(FrontendLexicalEnvironmentError::ProviderUnavailable {
                message: "this inspector only accepts dependency-free sources".into(),
            });
        }
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1).peekable();
    let flag =
        args.next_if(|arg| matches!(arg.as_str(), "--algorithm" | "--registration" | "--bounds"));
    let mode = flag.as_deref();
    let args: Vec<_> = args.collect();
    match args.as_slice() {
        [file] => inspect("source", file, None, mode),
        [file, range] => inspect("source", file, Some(range), mode),
        [before, left, after, right] => {
            inspect("before", before, Some(left), mode)?;
            inspect("after", after, Some(right), mode)
        }
        _ => Err(
            "usage: surface_recovery [--algorithm|--registration|--bounds] FILE [START..END [AFTER START..END]]"
                .into(),
        ),
    }
}

fn inspect(
    side: &str,
    file: &str,
    selection: Option<&str>,
    mode: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    let path = std::path::absolute(file)?;
    let root = path
        .ancestors()
        .find(|p| p.ends_with("src"))
        .and_then(Path::parent)
        .ok_or("expected a file under src/")?;
    let normalized_path = normalize_path(root, &path)?;
    let module = normalized_path
        .as_str()
        .strip_prefix("src/")
        .and_then(|name| name.strip_suffix(".miz"))
        .ok_or("unexpected normalized source path")?;
    let input = SourceInput {
        package_id: PackageId::new("inspector"),
        module_path: ModulePath::new(module.replace('/', ".")),
        normalized_path,
        edition: Edition::new("2026"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let disk = DiskSourceLoader::new(root);
    let registry = SnapshotRegistry::new();
    // One local module with an empty dependency lock and no verifier settings.
    let (_, _lease, mut files) = registry.load_snapshot(
        InMemorySessionIdAllocator::new().next_request_id()?,
        (
            WorkspaceRoot::new(root.to_str().ok_or("non-UTF-8 root")?),
            vec![],
            hash_text(""),
            ToolchainInfo::new("surface_recovery"),
            hash_text(""),
        ),
        vec![(disk.clone(), input)],
    )?;
    let (loaded, _) = files.pop().ok_or("no disk source")?;
    let frontend = Frontend::new(
        FrontendSourceLoader::new(disk),
        NoDependencies,
        MizarParserSeam,
    );
    let output = frontend.run_loaded(source_unit_from_loaded(loaded, path.clone()))?;
    let source = &output.source;

    // Disk loading retains normalized text. Check the captured text and map
    // together, since different on-disk line endings can load identically.
    let original = std::fs::read_to_string(&path)?;
    let (text, segments) = normalize_source_text(&original);
    if text != source.source_text.as_ref()
        || segments.as_ref() != source.loading_map.as_ref().map(|map| &map.segments)
    {
        return Err("source changed during inspection".into());
    }
    println!("\n{side} {file:?}");
    let mut target = None;
    if let Some(selection) = selection {
        let (start, end) = selection.split_once("..").ok_or("expected START..END")?;
        let range = start.parse::<usize>()?..end.parse::<usize>()?;
        let excerpt = original
            .get(range.clone())
            .ok_or("invalid original UTF-8 byte range")?;
        println!("target {range:?} {excerpt:?}");
        target = Some(range);
    }
    let bytes = |r: SourceRange| -> Result<Range<usize>, String> {
        source
            .line_map
            .validate_range(r)
            .map_err(|e| format!("{e:?}"))?;
        let mut span = TextRange::new(r.start, r.end);
        if let Some(map) = &source.loading_map {
            span = map
                .original_range_for_loaded(r.source_id, span)
                .map_err(|e| format!("{e:?}"))?
                .original;
        }
        Ok(span.start..span.end)
    };
    let show = |r| -> Result<String, String> {
        let raw = bytes(r)?;
        let at = source
            .line_map
            .line_column_range(r)
            .map_err(|e| format!("{e:?}"))?
            .start;
        let excerpt = original.get(raw.clone()).ok_or("invalid original span")?;
        let mut label = format!("{raw:?} @{}:{} {excerpt:?}", at.line, at.column);
        if raw.is_empty() {
            let start = original[..raw.start].rfind('\n').map_or(0, |i| i + 1);
            let line = original[start..].split('\n').next().unwrap_or_default();
            label.push_str(&format!(" on line {line:?}"));
        }
        Ok(label)
    };

    println!("diagnostics ({})", output.diagnostics.len());
    for d in &output.diagnostics {
        println!("  {:?} {:?}", d.code, d.message);
        match &d.location {
            DiagnosticLocation::SourceRange(r) => println!("    primary {}", show(*r)?),
            DiagnosticLocation::SourceLoad(load) => println!("    primary {load:?}"),
        }
        for anchor in &d.secondary {
            match anchor {
                SourceAnchor::Range(r) => println!("    secondary range {}", show(*r)?),
                SourceAnchor::Point { source_id, offset } => {
                    let point = SourceRange {
                        source_id: *source_id,
                        start: *offset,
                        end: *offset,
                    };
                    println!("    secondary point {}", show(point)?);
                }
                other => println!("    secondary {other:?}"),
            }
        }
        if let Some(note) = &d.recovery_note {
            println!("    recovery_note {note:?}");
        }
    }

    let Some(ast) = &output.ast else {
        println!("no SurfaceAst");
        return Ok(());
    };
    if ast.source_id != source.source_id {
        return Err("AST source mismatch".into());
    }
    // Includes root-only recovery. Skips can have no children, so use the
    // parser's explicit trivia spans and the same output's real tokens.
    let recovered = ast
        .node_views()
        .filter(|n| n.is_recovered())
        .collect::<Vec<_>>();
    println!("AST recovery ({})", recovered.len());
    for node in recovered {
        println!("  {:?} {}", node.kind(), show(node.range())?);
    }
    for skip in ast.trivia().skipped_token_ranges() {
        println!("  skipped {:?} {}", skip.reason, show(skip.range)?);
        for token in &output.tokens.tokens {
            let r = token.span;
            if r.source_id == skip.range.source_id
                && skip.range.start <= r.start
                && r.end <= skip.range.end
            {
                println!("    skipped token {}", show(r)?);
            }
        }
    }

    let overlaps = |r, target: &Range<usize>| -> Result<bool, String> {
        let span = bytes(r)?;
        Ok(if span.is_empty() || target.is_empty() {
            span.start <= target.end && target.start <= span.end
        } else {
            span.start < target.end && target.start < span.end
        })
    };
    if mode == Some("--algorithm") {
        algorithm::inspect(ast, target.as_ref(), overlaps, show, bytes)?;
        return Ok(());
    }

    let registrations = mode == Some("--registration");
    let bounds = mode == Some("--bounds");
    let items = ast
        .node_views()
        .filter_map(|n| n.as_item_list())
        .flat_map(|n| n.child_views());
    let mut roots = Vec::new();
    if registrations {
        println!(
            "registration syntax only, local source {} {:?}, original bytes",
            ast.source_id.to_nonportable_provenance_string(),
            source.normalized_path.as_str()
        );
        // Stop at a block so its parameters and items stay together. A
        // definition-local registration has no registration block parent.
        for item in items {
            let mut pending = vec![item];
            while let Some(node) = pending.pop() {
                match node.syntax_kind() {
                    K::RegistrationBlockItem
                    | K::ExistentialRegistration
                    | K::ConditionalRegistration
                    | K::FunctorialRegistration
                    | K::ReductionRegistration => roots.push(node),
                    K::DefinitionBlockItem | K::AnnotatedDefinitionContent | K::VisibleItem => {
                        for &child in node.children().iter().rev() {
                            pending.push(ast.node_view(child).ok_or("missing AST child")?);
                        }
                    }
                    _ => {}
                }
            }
        }
    } else {
        if bounds {
            println!(
                "bounds syntax only, local source {} {:?}, original bytes",
                ast.source_id.to_nonportable_provenance_string(),
                source.normalized_path.as_str()
            );
        } else {
            println!("top-level items in source order");
        }
        roots.extend(items.chain(ast.expression_view()));
    }
    let mut matches = 0;
    for item in roots {
        if !registrations && !bounds {
            if Some(item.id()) == ast.expression_root() {
                println!("standalone expression");
            }
            println!("  {:?} {}", item.syntax_kind(), show(item.range())?);
            if target.is_none() {
                continue;
            }
        }
        // A missing child may sit beyond its parent's last real token.
        let mut stack = vec![(item, 0)];
        let mut tree = Vec::new();
        while let Some((node, depth)) = stack.pop() {
            let hit = match &target {
                Some(span) => overlaps(node.range(), span)?,
                None => false,
            };
            tree.push((node, depth, hit));
            for &child in node.children().iter().rev() {
                stack.push((ast.node_view(child).ok_or("missing AST child")?, depth + 1));
            }
        }
        if bounds {
            if !tree.iter().any(|(node, _, hit)| {
                (target.is_none() || *hit)
                    && matches!(
                        node.syntax_kind(),
                        K::QuantifiedFormula | K::SetComprehension | K::TypeExpression
                    )
            }) {
                continue;
            }
            matches += 1;
            println!("  {:?} {}", item.syntax_kind(), show(item.range())?);
            let mut path = Vec::new();
            for (node, depth, hit) in tree {
                path.truncate(depth);
                let parent = path.last().map(|&(kind, _)| kind);
                let kind = node
                    .as_token()
                    .map_or(node.syntax_kind(), |token| token.kind.syntax_kind());
                path.push((kind, bytes(node.range())?));
                let role = match (parent, kind) {
                    (_, K::QuantifiedFormula | K::SetComprehension) => "owner",
                    (_, K::QuantifierVariableSegment | K::ComprehensionVariableSegment) => {
                        "segment"
                    }
                    (
                        Some(K::QuantifierVariableSegment | K::ComprehensionVariableSegment),
                        K::TokenIdentifier,
                    ) => "declaration",
                    (_, K::TypeExpression) => "type",
                    (_, K::TypeHead | K::TypeArguments) => "type syntax",
                    (Some(K::TypeArguments), K::TermExpression) => "argument",
                    (Some(K::SetComprehension), K::TermExpression) => "mapper",
                    (Some(K::SetComprehension), K::FormulaExpression) => "filter",
                    _ => continue,
                };
                let mark = if hit { '*' } else { ' ' };
                println!("    {mark} {role} {kind:?} {}", show(node.range())?);
                print!("      path");
                for (kind, span) in &path {
                    print!(" > {kind:?} {span:?}");
                }
                println!();
            }
            continue;
        }
        if target.is_some() && !tree.iter().any(|(_, _, hit)| *hit) {
            continue;
        }
        matches += 1;
        let mut parents = Vec::new();
        for (node, depth, hit) in tree {
            if registrations {
                parents.truncate(depth);
                let kind = node.syntax_kind();
                if !hit && node.as_token().is_some() && kind != K::TokenIdentifier {
                    continue;
                }
                parents.push(format!("{kind:?} {:?}", bytes(node.range())?));
                if hit
                    && matches!(
                        kind,
                        K::RegistrationParameter
                            | K::QualifiedVariableSegment
                            | K::ConditionList
                            | K::CorrectnessCondition
                            | K::JustificationClause
                            | K::ProofBlock
                    )
                {
                    println!("      path {}", parents.join(" > "));
                }
            }
            let mark = if hit { '*' } else { ' ' };
            let kind = if node.as_token().is_some() {
                format!("{:?}", node.syntax_kind())
            } else {
                format!("{:?}", node.kind())
            };
            println!(
                "    {mark} {}{kind} {}",
                "  ".repeat(depth),
                show(node.range())?
            );
        }
    }
    if bounds {
        println!("matching items with bounds {matches}");
    } else if registrations {
        println!("matching registration trees {matches}");
    } else if target.is_some() {
        println!("matching trees {matches}");
    }
    Ok(())
}
