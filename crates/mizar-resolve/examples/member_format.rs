//! Run `cargo run --locked --offline -p mizar-resolve --example member_format -- ROOT --package NAME`
//! or replace `--package NAME` with `--workspace`. Keep the locked workspace unchanged
//! during inspection. Rows describe the bytes read, with no freshness or proof status.
//! A successful run can report formatting issues.
//! Append `--detailed` to list changes per member source. Original UTF-8 byte
//! ranges are zero-based and half-open. Lines start at 1 and advance at LF.
//! An empty range at the original EOF marks a final LF insertion.

use mizar_resolve::imports::LockedWorkspace;
use mizar_session::{LoadingMapSegment, WorkspaceRoot, normalize_source_text};
use std::{env, fs};

fn normalization_positions(
    text: &str,
    normalized: &str,
    segments: &[LoadingMapSegment],
) -> Result<Vec<String>, &'static str> {
    use LoadingMapSegment::{NormalizedNewline, Original, RemovedLeadingBom};
    let invalid = "invalid normalization map";
    let mut changes = Vec::new();
    // Session emits an empty Original after a BOM-only source.
    let bom_only = normalized.is_empty() && segments.len() == 2;
    let (mut raw_end, mut loaded_end, mut line) = (0, 0, 1usize);
    for &segment in segments {
        let (original, loaded) = match segment {
            RemovedLeadingBom { original } => {
                if raw_end != 0
                    || original.start != 0
                    || text.get(..original.end) != Some("\u{feff}")
                {
                    return Err(invalid);
                }
                raw_end = original.end;
                changes.push(format!("RemovedLeadingBom bytes=[0,{raw_end})"));
                continue;
            }
            NormalizedNewline { original, loaded } | Original { original, loaded } => {
                (original, loaded)
            }
            _ => return Err("unknown normalization segment"),
        };
        if original.start != raw_end || loaded.start != loaded_end {
            return Err(invalid);
        }
        let raw = text.get(raw_end..original.end).ok_or(invalid)?;
        let mapped = normalized.get(loaded_end..loaded.end).ok_or(invalid)?;
        if matches!(segment, NormalizedNewline { .. }) {
            if raw != "\r\n" || mapped != "\n" {
                return Err(invalid);
            }
            changes.push(format!(
                "NormalizedNewline bytes=[{raw_end},{}) line={line}",
                original.end
            ));
        } else if raw != mapped || (raw.is_empty() && !bom_only) {
            return Err(invalid);
        }
        line += raw.matches('\n').count();
        raw_end = original.end;
        loaded_end = loaded.end;
    }
    if raw_end != text.len() || loaded_end != normalized.len() || changes.is_empty() {
        return Err(invalid);
    }
    Ok(changes)
}

fn inspect(
    root: &WorkspaceRoot,
    name: Option<&str>,
    detailed: bool,
) -> Result<Vec<String>, String> {
    let locked = LockedWorkspace::read(root, name)?;
    let mut rows = Vec::new();
    for (key, member, _) in locked.members() {
        for file in &member.files {
            let path = &file.normalized_path;
            let source = format!("{}@{} {path}", key.name, key.version);
            let text = fs::read_to_string(member.root.join(path))
                .map_err(|err| format!("{source}: {err}"))?;
            let (normalized, map) = normalize_source_text(&text);
            let missing_newline = !text.is_empty() && !text.ends_with('\n');
            if detailed {
                let mut changes = match map {
                    Some(segments) => normalization_positions(&text, &normalized, &segments)
                        .map_err(|err| format!("{source}: {err}"))?,
                    None if normalized == text => Vec::new(),
                    None => return Err(format!("{source}: missing normalization map")),
                };
                if missing_newline {
                    let eof = text.len();
                    changes.push(format!("InsertFinalLf bytes=[{eof},{eof})"));
                }
                rows.push(format!(
                    "{}@{} source={:?} path={path:?} changes={}",
                    key.name,
                    key.version,
                    key.source,
                    changes.len()
                ));
                rows.extend(changes.into_iter().map(|change| format!("  {change}")));
                continue;
            }
            let normalization = map.is_some();
            rows.push(format!(
                "{source} normalization={normalization} missing_final_newline={missing_newline}"
            ));
        }
    }
    Ok(rows)
}

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let (selection, detailed) = match args.as_slice() {
        [selection @ .., flag] if flag == "--detailed" => (selection, true),
        selection => (selection, false),
    };
    let (root, name) = match selection {
        [root, scope] if scope == "--workspace" => (root, None),
        [root, scope, name] if scope == "--package" => (root, Some(name.as_str())),
        _ => return Err("expected ROOT (--workspace | --package NAME) [--detailed]".into()),
    };
    let rows = inspect(&WorkspaceRoot::new(root), name, detailed)?;
    if rows.is_empty() {
        return Err("no member sources to inspect".into());
    }
    println!("requested {}", args[1..].join(" "));
    for row in rows {
        println!("{row}");
    }
    Ok(())
}

#[test]
fn detailed_positions_validate_original_and_loaded_ranges() {
    let text = "\u{feff}::: café\r\ntheorem T: thesis;\r\n";
    let (normalized, map) = normalize_source_text(text);
    let segments = map.unwrap();
    let positions =
        |segments: &[LoadingMapSegment]| normalization_positions(text, &normalized, segments);
    assert_eq!(
        positions(&segments).unwrap(),
        [
            "RemovedLeadingBom bytes=[0,3)",
            "NormalizedNewline bytes=[12,14) line=1",
            "NormalizedNewline bytes=[32,34) line=2",
        ]
    );
    assert!(positions(&segments[..4]).is_err());
    assert!(positions(&segments[1..]).is_err());
    let mut bad = segments.clone();
    if let LoadingMapSegment::NormalizedNewline { loaded, .. } = &mut bad[4] {
        loaded.end = usize::MAX;
    }
    assert!(positions(&bad).is_err());
    let mut bad = segments;
    if let LoadingMapSegment::Original { original, .. } = &mut bad[1] {
        original.end = 11; // inside é
    }
    assert!(positions(&bad).is_err());
}

#[test]
fn same_nested_path_has_distinct_formatting_per_member() {
    let root = env::temp_dir().join(format!("member-format-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver = '3'\nmembers = ['ridge', 'basin']\n",
    )
    .unwrap();
    let sources = [
        ("ridge", "flint", ":: ridge\r\n"),
        ("basin", "flintstone", ":: basin"),
    ];
    let mut lock = String::from("version = 4\n");
    let path = "src/strata/chert.miz";
    for (dir, name, text) in sources {
        let member = root.join(dir);
        fs::create_dir_all(member.join("src/strata")).unwrap();
        let package = format!("name = '{name}'\nversion = '0.2.0'\n");
        lock.push_str(&format!("\n[[package]]\n{package}"));
        fs::write(
            member.join("Cargo.toml"),
            format!("[package]\n{package}edition = '2024'\n"),
        )
        .unwrap();
        fs::write(member.join("src/lib.rs"), "").unwrap();
        fs::write(member.join(path), text).unwrap();
    }
    fs::write(root.join("Cargo.lock"), lock).unwrap();

    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let ridge = "flint@0.2.0 src/strata/chert.miz normalization=true missing_final_newline=false";
    let basin =
        "flintstone@0.2.0 src/strata/chert.miz normalization=false missing_final_newline=true";
    assert_eq!(inspect(&workspace, Some("flint"), false).unwrap(), [ridge]);
    assert_eq!(
        inspect(&workspace, Some("flintstone"), false).unwrap(),
        [basin]
    );
    let mut rows = inspect(&workspace, None, false).unwrap();
    rows.sort();
    assert_eq!(rows, [ridge, basin]);
    for (dir, _, text) in sources {
        assert_eq!(
            fs::read(root.join(dir).join(path)).unwrap(),
            text.as_bytes()
        );
    }
    fs::remove_dir_all(root).unwrap();
}
