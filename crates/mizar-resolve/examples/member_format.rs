//! Run `cargo run --locked --offline -p mizar-resolve --example member_format -- ROOT --package NAME`
//! or replace `--package NAME` with `--workspace`. Keep the locked workspace unchanged
//! during inspection. Rows describe the bytes read, with no freshness or proof status.
//! A successful run can report formatting issues.

use mizar_resolve::imports::LockedWorkspace;
use mizar_session::{WorkspaceRoot, normalize_source_text};
use std::{env, fs};

fn inspect(root: &WorkspaceRoot, name: Option<&str>) -> Result<Vec<String>, String> {
    let locked = LockedWorkspace::read(root, name)?;
    let mut rows = Vec::new();
    for (key, member, _) in locked.members() {
        for file in &member.files {
            let path = &file.normalized_path;
            let source = format!("{}@{} {path}", key.name, key.version);
            let text = fs::read_to_string(member.root.join(path))
                .map_err(|err| format!("{source}: {err}"))?;
            let normalization = normalize_source_text(&text).1.is_some();
            let missing_newline = !text.is_empty() && !text.ends_with('\n');
            rows.push(format!(
                "{source} normalization={normalization} missing_final_newline={missing_newline}"
            ));
        }
    }
    Ok(rows)
}

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let (root, name) = match args.as_slice() {
        [root, scope] if scope == "--workspace" => (root, None),
        [root, scope, name] if scope == "--package" => (root, Some(name.as_str())),
        _ => return Err("expected ROOT (--workspace | --package NAME)".into()),
    };
    let rows = inspect(&WorkspaceRoot::new(root), name)?;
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
    assert_eq!(inspect(&workspace, Some("flint")).unwrap(), [ridge]);
    assert_eq!(inspect(&workspace, Some("flintstone")).unwrap(), [basin]);
    let mut rows = inspect(&workspace, None).unwrap();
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
