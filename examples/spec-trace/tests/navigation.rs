use std::process::Command;

#[test]
fn follow_the_sidecar_in_both_directions() {
    let query = |selector: &str, key: &str| {
        Command::new(env!("CARGO_BIN_EXE_spec-trace"))
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
            .args(["examples/spec-trace", selector, key])
            .output()
            .unwrap()
    };
    let path = "examples/spec-trace/lexical/pass_identifier_001.expect.toml";
    let linked = query("--spec", "demo.identifier");
    let unlisted = query("--spec", "demo.encoding");
    let reverse = query("--expect", path);
    for result in [&linked, &unlisted, &reverse] {
        assert!(result.status.success(), "{result:?}");
    }
    let linked = String::from_utf8(linked.stdout).unwrap();
    assert!(linked.contains(r#"spec="demo.identifier" source="doc/spec/en/02.lexical_structure.md" section="2.6 Identifiers""#));
    assert!(linked.contains("shape=pass_and_fail stored=covered listed=1"));
    assert!(linked.contains(r#"computed=partial missing=["fail"]"#));
    assert!(linked.contains("evidence pass=1 fail=0"));
    assert!(linked.contains(r#"reciprocal case="pass_identifier_001""#));
    assert!(linked.contains(&format!(
        r#"source="examples/spec-trace/lexical/pass_identifier_001.src" expectation="{path}""#
    )));
    assert!(!linked.contains("demo.encoding"));

    let unlisted = String::from_utf8(unlisted.stdout).unwrap();
    assert!(unlisted.contains(r#"computed=planned missing=["pass"]"#));
    assert!(unlisted.contains("evidence pass=0 fail=0"));
    assert!(unlisted.contains(r#"unlisted case="pass_identifier_001""#));
    assert_eq!(reverse.stdout, (unlisted + &linked).as_bytes());
    for miss in [
        query("--spec", "demo.ident"),
        query("--expect", "pass_identifier_001.expect.toml"),
    ] {
        assert!(!miss.status.success());
        assert!(miss.stdout.is_empty());
    }
}
