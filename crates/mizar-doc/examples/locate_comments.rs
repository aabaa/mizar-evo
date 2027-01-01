//! Find detached prose in a saved file. Run from the repository root.
//!
//!     cargo run --locked -p mizar-doc --example locate_comments -- /path/to/package src/garden.miz
//!     cargo run --locked -p mizar-doc --example locate_comments -- --orphan-queue /path/to/package src/garden.miz
//!
//! `--orphan-queue` lists only interrupted and end-of-file documentation blocks
//! by original line, byte range and reason, without prose or declaration names.
//! Blocks with no public preview target contribute only to the unknown count.
//!
//! Use a locked Cargo package at the workspace root. Positions are one-based
//! lines and Unicode scalar columns (including a BOM), followed by zero-based,
//! half-open byte ranges in the original file. Quoted text includes line endings.
//! Example after a declaration has already ended
//!
//!     ::: Check the gap.
//!
//!     ::: Describes the new lemma.
//!     public lemma Bud: 2 = 2 proof thus 2 = 2; end;
//!
//! The first block is an interrupted orphan. Remove the blank line to include
//! it in the block attached to Bud. Rerun after saving. A file prefix belongs
//! to the module. Only public theorem and lemma source previews supply targets.
//! Other adjacent blocks may be private or unsupported. The default report can
//! contain private prose and makes no claim about publication or proof status.

use mizar_lexer::CommentKind;
use mizar_resolve::{
    imports::{LockedWorkspace, ModuleResolver},
    resolved_ast::ModuleId,
};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, LineMap, ModulePath, SessionIdAllocator,
    SnapshotRegistry, SourceInput, SourceOriginInput, TextRange, ToolchainInfo, WorkspaceRoot,
    hash_text, normalize_source_path,
};
use std::{collections::BTreeMap, error::Error, fmt::Write, fs, path::Path};

// Use the same private selection rules as the public source preview.
#[path = "../src/comments/source.rs"]
mod source;

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    print!("{}", run(&args)?);
    Ok(())
}

fn run(args: &[String]) -> Result<String, Box<dyn Error>> {
    match args {
        [flag, root, file] if flag == "--orphan-queue" => {
            // Resolver diagnostics may contain source details.
            locate(Path::new(root), file, true).map_err(|_| "orphan queue unavailable".into())
        }
        [root, file] if root != "--orphan-queue" => locate(Path::new(root), file, false),
        _ => Err("usage: locate_comments [--orphan-queue] PACKAGE_ROOT src/FILE.miz".into()),
    }
}

fn locate(root: &Path, file: &str, queue: bool) -> Result<String, Box<dyn Error>> {
    const EOF: &str = "orphan (end of file)";
    const INTERRUPTED: &str = "orphan (interrupted)";
    const UNKNOWN: &str = "no public preview target";

    let root = root.canonicalize()?;
    let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-Unicode package path")?);
    let locked = LockedWorkspace::read(&workspace, None)?;
    let (_, package, manifest) = locked
        .members()
        .find(|(_, p, _)| p.root == root)
        .ok_or("expected a package at the workspace root")?;
    let path = root.join(file);
    let normalized_path = normalize_source_path(&root, &path)?;
    let selected = package
        .files
        .iter()
        .find(|f| f.normalized_path == normalized_path.as_str())
        .ok_or("expected a package source file")?;
    let module = ModulePath::new(
        selected
            .source_relative_path
            .strip_suffix(".miz")
            .ok_or("expected .miz")?
            .replace('/', "."),
    );
    let entry = ModuleId::new(package.package_id.clone(), module.clone());
    let input = SourceInput {
        package_id: package.package_id.clone(),
        module_path: module,
        normalized_path,
        edition: package.edition.clone(),
        origin: SourceOriginInput::Disk { path },
    };
    let ids = InMemorySessionIdAllocator::new();
    let registry = SnapshotRegistry::new();
    let (snapshot, _lease, loaded) = registry.load_snapshot(
        ids.next_request_id()?,
        (
            workspace.clone(),
            vec![],
            hash_text(&fs::read_to_string(root.join("Cargo.lock"))?),
            ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
            manifest,
        ),
        vec![(DiskSourceLoader::new(&root), input)],
    )?;
    let (saved, _) = &loaded[0];
    // Resolver may discard ordinary-only trivia. Observe the same Frontend run.
    let mut capture = None;
    let graph = ModuleResolver::load_with_frontends(
        &workspace,
        &entry,
        saved.source_hash,
        snapshot.id,
        &ids,
        &Default::default(),
        |id, output, witness| {
            if id != &entry {
                return Ok(());
            }
            let ast = output.ast.as_ref().ok_or("missing source AST")?;
            if ast.nodes().iter().any(|n| n.recovered) || !witness.matches_output(output) {
                return Err("incomplete or recovered source".into());
            }
            let unit = &output.source;
            if unit.normalized_path != saved.normalized_path
                || unit.source_text != saved.text
                || unit.edition != saved.edition
                || unit.loading_map.as_ref().map(|m| &m.segments)
                    != saved.loading_map.as_ref().map(|m| &m.segments)
            {
                return Err("source capture mismatch".into());
            }
            // Tokens can prove an interruption, never ownership.
            let text = witness.loaded_text();
            let tokens = &output.tokens.tokens;
            let mut blocks = Vec::new();
            for block in witness.comments().chunk_by(|a, b| {
                a.kind == CommentKind::Documentation
                    && b.kind == CommentKind::Documentation
                    && source::adjacent(text, a.span.end, b.span.start)
            }) {
                let start = block[0].span.start;
                let end = block[block.len() - 1].span.end;
                let next = tokens.partition_point(|t| t.span.start < end);
                let status = if block[0].kind != CommentKind::Documentation {
                    "ordinary"
                } else if next == 0 {
                    "module prefix"
                } else if next == tokens.len() {
                    EOF
                } else if !source::adjacent(text, end, tokens[next].span.start) {
                    INTERRUPTED
                } else {
                    UNKNOWN
                };
                blocks.push(((start, end), status));
            }
            capture = Some((blocks, !output.preprocessed.doc_comments.is_empty()));
            Ok(())
        },
    )?;
    let (blocks, has_docs) = capture.ok_or("missing source witness")?;
    let raw = match graph.source_comments(&entry) {
        Some(witness) => witness.original_text(),
        None if saved.loading_map.is_none() && !has_docs => &saved.text,
        None => return Err("missing retained source".into()),
    };
    let lines = LineMap::new(saved.source_id, raw);
    let position = |range: TextRange| -> Result<_, Box<dyn Error>> {
        let original = match &saved.loading_map {
            Some(map) => {
                map.original_range_for_loaded(saved.source_id, range)
                    .map_err(|_| "unmapped source range")?
                    .original
            }
            None => range,
        };
        let pos = lines
            .line_column_for_source(saved.source_id, original.start)
            .map_err(|_| "invalid original position")?;
        let location = if queue {
            format!("line {} [{}..{})", pos.line, original.start, original.end)
        } else {
            format!(
                "{}:{}:{} [{}..{})",
                saved.normalized_path.as_str(),
                pos.line,
                pos.column,
                original.start,
                original.end
            )
        };
        Ok((
            location,
            raw.get(original.start..original.end)
                .ok_or("invalid original range")?,
        ))
    };

    if !graph.summary().reexports.is_empty() {
        return Err("unsupported re-exports".into());
    }
    let mut attached = BTreeMap::new();
    for item in graph
        .public_inventory()
        .ok_or("incomplete public inventory")?
    {
        if item.visibility != "public"
            || !matches!(item.declaration_kind.as_str(), "theorem" | "lemma")
        {
            continue;
        }
        let range = TextRange::new(
            item.source_range.start_byte.try_into()?,
            item.source_range.end_byte.try_into()?,
        );
        if let Some(block) = source::source_lines(&graph, &entry, range) {
            let key = (block[0].span.start, block[block.len() - 1].span.end);
            if attached
                .insert(key, (position(range)?.0, &item.rendered_signature))
                .is_some()
            {
                return Err("ambiguous declaration".into());
            }
        }
    }
    let mut report = String::new();
    let (mut orphans, mut unknown) = (0usize, 0usize);
    if !queue && blocks.is_empty() {
        report.push_str("No comments.\n");
    }
    for ((start, end), status) in blocks {
        let (here, prose) = position(TextRange::new(start, end))?;
        if let Some((target, signature)) = attached.remove(&(start, end)) {
            if !queue {
                writeln!(report, "{here} attached -> {target} {signature} {prose:?}")?;
            }
        } else if queue {
            match status {
                INTERRUPTED | EOF => {
                    writeln!(report, "{here} {status}")?;
                    orphans += 1;
                }
                UNKNOWN => unknown += 1,
                _ => {}
            }
        } else {
            writeln!(report, "{here} {status} {prose:?}")?;
        }
    }
    if !attached.is_empty() || !graph.documentation_current(snapshot.id) {
        return Err("inconsistent or stale source".into());
    }
    if queue {
        writeln!(report, "confirmed orphans: {orphans}")?;
        writeln!(report, "unknown ({UNKNOWN}): {unknown}")?;
    }
    Ok(report)
}

#[test]
fn locate_original_blocks_in_a_locked_package() -> Result<(), Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!("mizar-margins-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "")?;
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='margins'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    )?;
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname = \"margins\"\nversion = \"0.1.0\"\n",
    )?;
    let file = "src/tree.miz";
    let raw = concat!(
        "\u{feff}::: Intro\r\n",
        "theorem Start: 3 = 3 proof thus 3 = 3; end;\r\n",
        "::: 双\r\n\r\n",
        "::: 双\r\n  :::\r\n  ::: Next\r\n",
        "public lemma Leaf: 3 = 3 proof thus 3 = 3; end;\r\n",
        "::: Aside\r\n::= ::: inside =::\r\n",
        "::: Quiet\r\nprivate lemma Hide: 3 = 3 proof thus 3 = 3; end;\r\n",
        "::: Last",
    );
    fs::write(root.join(file), raw)?;
    let report = locate(&root, file, false)?;
    assert_eq!(fs::read_to_string(root.join(file))?, raw);
    assert_eq!(
        report,
        r#"src/tree.miz:1:2 [3..14) module prefix "::: Intro\r\n"
src/tree.miz:3:1 [59..68) orphan (interrupted) "::: 双\r\n"
src/tree.miz:5:1 [70..98) attached -> src/tree.miz:8:8 [105..145) lemma Leaf : 3 = 3 "::: 双\r\n  :::\r\n  ::: Next\r\n"
src/tree.miz:9:1 [147..158) orphan (interrupted) "::: Aside\r\n"
src/tree.miz:10:1 [158..176) ordinary "::= ::: inside =::"
src/tree.miz:11:1 [178..189) no public preview target "::: Quiet\r\n"
src/tree.miz:13:1 [239..247) orphan (end of file) "::: Last"
"#
    );
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn orphan_queue_keeps_private_and_unsupported_blocks_unknown() -> Result<(), Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!("mizar-queue-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "")?;
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='queue'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    )?;
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname = \"queue\"\nversion = \"0.1.0\"\n",
    )?;
    let file = "src/notes.miz";
    let raw = concat!(
        "\u{feff}::: Overview\r\n",
        "theorem First: 1 = 1 proof thus 1 = 1; end;\r\n",
        "  ::: 未整理\r\n  ::: continuation\r\n\r\n",
        "::: For the reader\r\n",
        "public theorem Second: 2 = 2 proof thus 2 = 2; end;\r\n",
        "::: Review\r\n:: Internal note\r\n",
        "::: Local only\r\n",
        "private lemma Detail: 4 = 4 proof thus 4 = 4; end;\r\n",
        "definition\r\nlet x, y be set;\r\n",
        "::: Outside preview\r\npublic func Infix: x combine y -> set equals x;\r\nend;\r\n",
        "::: Pending",
    );
    fs::write(root.join(file), raw)?;
    let report = run(&[
        "--orphan-queue".into(),
        root.to_str().ok_or("non-Unicode root")?.into(),
        file.into(),
    ])?;
    assert_eq!(fs::read_to_string(root.join(file))?, raw);
    assert_eq!(
        report,
        "line 3 [64..99) orphan (interrupted)\n\
         line 8 [174..186) orphan (interrupted)\n\
         line 17 [378..389) orphan (end of file)\n\
         confirmed orphans: 3\n\
         unknown (no public preview target): 2\n"
    );
    print!("{report}");
    fs::remove_dir_all(root)?;
    Ok(())
}
