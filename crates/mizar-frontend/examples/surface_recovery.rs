//! Inspect one dependency-free file under a package's src directory.
//! Run `cargo run --frozen -p mizar-frontend --example surface_recovery --`
//! with `FILE`, `FILE START..END`, or `BEFORE START..END AFTER START..END`.
//! Start with FILE to find diagnostic and item ranges. Ranges are half-open
//! original UTF-8 bytes. @line:column is one-based in the loaded text.
//! Indentation follows SurfaceAst children. A star marks overlap with the
//! selection, including both touching boundaries for a point.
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
use std::error::Error;
use std::ops::Range;
use std::path::Path;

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
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [file] => inspect("source", file, None),
        [file, range] => inspect("source", file, Some(range)),
        [before, left, after, right] => {
            inspect("before", before, Some(left))?;
            inspect("after", after, Some(right))
        }
        _ => Err("usage: surface_recovery FILE [START..END [AFTER START..END]]".into()),
    }
}

fn inspect(side: &str, file: &str, selection: Option<&str>) -> Result<(), Box<dyn Error>> {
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

    println!("top-level items in source order");
    let items = ast
        .node_views()
        .filter_map(|n| n.as_item_list())
        .flat_map(|n| n.child_views());
    let mut matches = 0;
    for item in items.chain(ast.expression_view()) {
        if Some(item.id()) == ast.expression_root() {
            println!("standalone expression");
        }
        println!("  {:?} {}", item.syntax_kind(), show(item.range())?);
        let Some(target) = &target else { continue };
        // A missing child may sit beyond its parent's last real token.
        let mut stack = vec![(item, 0)];
        let mut tree = Vec::new();
        while let Some((node, depth)) = stack.pop() {
            let span = bytes(node.range())?;
            let hit = if span.is_empty() || target.is_empty() {
                span.start <= target.end && target.start <= span.end
            } else {
                span.start < target.end && target.start < span.end
            };
            tree.push((node, depth, hit));
            for &child in node.children().iter().rev() {
                stack.push((ast.node_view(child).ok_or("missing AST child")?, depth + 1));
            }
        }
        if !tree.iter().any(|(_, _, hit)| *hit) {
            continue;
        }
        matches += 1;
        for (node, depth, hit) in tree {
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
    if target.is_some() {
        println!("matching trees {matches}");
    }
    Ok(())
}
