use super::{
    CanonicalHashDomain, CanonicalJson, FieldPath, HashClass, MinorVersionPolicy,
    PublishedArtifactPath, PublishedArtifactReadOptions, PublishedPathError, SchemaVersion,
    SchemaVersionError, SchemaVersionSupport, StoreIoError, StoreIoOperation, TEMP_FILE_PREFIX,
    artifact_hash_domain, canonical_json_string, commit_with_temporary_candidates,
    read_published_artifact, write_published_artifact,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static TEST_ROOT_COUNTER: AtomicU64 = AtomicU64::new(1);

#[test]
fn canonical_json_sorts_object_keys_and_ends_with_newline() {
    let first = CanonicalJson::object([
        ("zeta", CanonicalJson::integer(2)),
        ("alpha", CanonicalJson::integer(1)),
    ])
    .expect("unique keys");
    let second = CanonicalJson::object([
        ("alpha", CanonicalJson::integer(1)),
        ("zeta", CanonicalJson::integer(2)),
    ])
    .expect("unique keys");

    assert_eq!(
        canonical_json_string(&first),
        canonical_json_string(&second)
    );
    assert_eq!(canonical_json_string(&first), "{\"alpha\":1,\"zeta\":2}\n");
}

#[test]
fn canonical_json_uses_required_string_escapes_only() {
    let value = CanonicalJson::string(
        "quote:\" slash:\\ backspace:\u{0008} tab:\t newline:\n formfeed:\u{000c} \
         carriage:\r ctrl:\u{001f} snow:\u{2603}",
    );

    assert_eq!(
        canonical_json_string(&value),
        "\"quote:\\\" slash:\\\\ backspace:\\b tab:\\t newline:\\n formfeed:\\f \
         carriage:\\r ctrl:\\u001f snow:\u{2603}\"\n"
    );
}

#[test]
fn canonical_json_rejects_duplicate_object_keys() {
    let error = CanonicalJson::object([
        ("alpha", CanonicalJson::integer(1)),
        ("alpha", CanonicalJson::integer(2)),
    ])
    .expect_err("duplicate key must be rejected");

    assert_eq!(
        error.to_string(),
        "duplicate canonical JSON object key `alpha`"
    );
}

#[test]
fn published_paths_reject_non_portable_or_escaping_spelling() {
    let cases = [
        ("", PublishedPathError::Empty),
        ("/absolute.json", PublishedPathError::Absolute),
        ("~/artifact.json", PublishedPathError::HomeRelative),
        ("module\\artifact.json", PublishedPathError::Backslash),
        ("module//artifact.json", PublishedPathError::EmptySegment),
        ("module/./artifact.json", PublishedPathError::CurrentSegment),
        ("module/../artifact.json", PublishedPathError::ParentSegment),
        ("C:/artifact.json", PublishedPathError::DrivePrefix),
        ("module/C:/artifact.json", PublishedPathError::DrivePrefix),
        ("module/artifact:ads.json", PublishedPathError::DrivePrefix),
    ];

    for (raw, reason) in cases {
        let error = PublishedArtifactPath::new(raw).expect_err("path must be rejected");
        assert!(
            matches!(error, StoreIoError::Path { reason: actual, .. } if actual == reason),
            "{raw} should fail with {reason:?}, got {error:?}"
        );
    }
}

#[test]
fn atomic_write_publishes_final_canonical_artifact_and_hash() {
    let root = TestArtifactRoot::new();
    let path = PublishedArtifactPath::new("modules/alpha.mizir.json").expect("valid path");
    let value = CanonicalJson::object([
        ("schema_version", CanonicalJson::string("1.0")),
        ("module", CanonicalJson::string("alpha")),
    ])
    .expect("unique keys");
    let domain = artifact_hash_domain("store-test", SchemaVersion::new(1, 0));

    let written =
        write_published_artifact(root.path(), &path, &value, &domain, &[]).expect("write succeeds");
    assert_eq!(written.path, path);
    assert_eq!(written.artifact_hash, domain.hash(&value, &[]));
    assert_eq!(
        fs::read(root.path().join(path.as_str())).expect("final artifact exists"),
        super::canonical_binary_bytes(&value).unwrap()
    );
    assert!(
        !fs::read_dir(root.path().join("modules"))
            .expect("published directory")
            .any(|entry| entry
                .expect("dir entry")
                .file_name()
                .to_string_lossy()
                .starts_with(TEMP_FILE_PREFIX)),
        "successful rename must not leave visible temporary files"
    );

    let read = read_published_artifact(
        root.path(),
        &path,
        PublishedArtifactReadOptions {
            artifact_hash_domain: Some(&domain),
            hash_excluded_paths: &[],
            expected_artifact_hash: Some(written.artifact_hash),
        },
    )
    .expect("read succeeds");
    assert_eq!(read.path, path);
    assert_eq!(read.value, value);
    assert_eq!(read.artifact_hash, Some(written.artifact_hash));
}

#[test]
fn published_artifact_write_is_deterministic_for_identical_inputs() {
    let root = TestArtifactRoot::new();
    let path = PublishedArtifactPath::new("modules/alpha.mizir.json").expect("valid path");
    let value = CanonicalJson::object([
        ("schema_version", CanonicalJson::string("1.0")),
        ("module", CanonicalJson::string("alpha")),
        ("exports", CanonicalJson::array([])),
    ])
    .expect("unique keys");
    let domain = artifact_hash_domain("store-test", SchemaVersion::new(1, 0));

    let first_write = write_published_artifact(root.path(), &path, &value, &domain, &[])
        .expect("first write succeeds");
    let first_bytes = fs::read(root.path().join(path.as_str())).expect("first artifact bytes");
    let second_write = write_published_artifact(root.path(), &path, &value, &domain, &[])
        .expect("second write succeeds");
    let second_bytes = fs::read(root.path().join(path.as_str())).expect("second artifact bytes");

    assert_eq!(first_write.path, second_write.path);
    assert_eq!(first_write.artifact_hash, second_write.artifact_hash);
    assert_eq!(first_write.artifact_hash, domain.hash(&value, &[]));
    assert_eq!(first_bytes, second_bytes);
    assert_eq!(first_bytes, super::canonical_binary_bytes(&value).unwrap());
}

#[test]
fn atomic_write_replaces_previous_complete_artifact() {
    let root = TestArtifactRoot::new();
    let path = PublishedArtifactPath::new("modules/alpha.mizir.json").expect("valid path");
    let domain = artifact_hash_domain("store-test", SchemaVersion::new(1, 0));
    let first = CanonicalJson::object([
        ("schema_version", CanonicalJson::string("1.0")),
        ("value", CanonicalJson::integer(1)),
    ])
    .expect("unique keys");
    let second = CanonicalJson::object([
        ("schema_version", CanonicalJson::string("1.0")),
        ("value", CanonicalJson::integer(2)),
    ])
    .expect("unique keys");

    let first_write =
        write_published_artifact(root.path(), &path, &first, &domain, &[]).expect("first write");
    assert_eq!(
        read_published_artifact(
            root.path(),
            &path,
            PublishedArtifactReadOptions {
                artifact_hash_domain: Some(&domain),
                hash_excluded_paths: &[],
                expected_artifact_hash: Some(first_write.artifact_hash),
            },
        )
        .expect("first read")
        .value,
        first
    );

    let interrupted = root.path().join("modules/.mizar-artifact-tmp-interrupted");
    fs::write(&interrupted, b"partial").unwrap();
    assert!(matches!(
        commit_with_temporary_candidates(
            &root.path().join(path.as_str()),
            &root.path().join("modules"),
            &super::canonical_binary_bytes(&second).unwrap(),
            [interrupted],
        ),
        Err(StoreIoError::TemporaryNameExhausted { .. })
    ));
    assert_eq!(
        read_published_artifact(root.path(), &path, Default::default())
            .unwrap()
            .value,
        first
    );

    let second_write = write_published_artifact(root.path(), &path, &second, &domain, &[])
        .expect("replacement write");
    let read = read_published_artifact(
        root.path(),
        &path,
        PublishedArtifactReadOptions {
            artifact_hash_domain: Some(&domain),
            hash_excluded_paths: &[],
            expected_artifact_hash: Some(second_write.artifact_hash),
        },
    )
    .expect("replacement read");

    assert_eq!(read.value, second);
    assert_ne!(first_write.artifact_hash, second_write.artifact_hash);
}

#[test]
fn stale_temporary_name_collision_retries_before_publishing() {
    let root = TestArtifactRoot::new();
    let final_path = root.path().join("alpha.json");
    let stale_temp = root.path().join(".mizar-artifact-tmp-stale-alpha.json");
    let fresh_temp = root.path().join(".mizar-artifact-tmp-fresh-alpha.json");
    fs::write(&stale_temp, b"stale").expect("stale temp fixture");
    let value = CanonicalJson::object([("schema_version", CanonicalJson::string("1.0"))])
        .expect("unique keys");
    let bytes = super::canonical_binary_bytes(&value).unwrap();

    commit_with_temporary_candidates(
        &final_path,
        root.path(),
        &bytes,
        [stale_temp.clone(), fresh_temp.clone()],
    )
    .expect("retry should publish with second temp candidate");

    assert_eq!(fs::read(&final_path).expect("published artifact"), bytes);
    assert!(
        stale_temp.exists(),
        "stale temp files from other sessions must not be removed on collision"
    );
    assert!(
        !fresh_temp.exists(),
        "successful publish should rename away the temp file it created"
    );
}

#[test]
fn write_creates_fresh_artifact_root_before_canonicalizing_it() {
    let root = TestArtifactRoot::new_removed();
    let path = PublishedArtifactPath::new("alpha.json").expect("valid path");
    let value = CanonicalJson::object([("schema_version", CanonicalJson::string("1.0"))])
        .expect("unique keys");
    let domain = artifact_hash_domain("store-test", SchemaVersion::new(1, 0));

    write_published_artifact(root.path(), &path, &value, &domain, &[])
        .expect("write creates artifact root");

    assert!(root.path().join("alpha.json").is_file());
}

#[test]
fn interrupted_temporary_file_is_not_visible_as_final_artifact() {
    let root = TestArtifactRoot::new();
    let final_path = PublishedArtifactPath::new("modules/alpha.json").expect("valid path");
    let partial_dir = root.path().join("modules");
    fs::create_dir_all(&partial_dir).expect("partial directory");
    fs::write(
        partial_dir.join(format!("{TEMP_FILE_PREFIX}-partial-alpha.json")),
        b"{\"schema_version\":",
    )
    .expect("partial temporary fixture");

    let error = read_published_artifact(
        root.path(),
        &final_path,
        PublishedArtifactReadOptions::default(),
    )
    .expect_err("reader must not discover temporary files");

    assert!(
        matches!(
            error,
            StoreIoError::Io {
                operation: StoreIoOperation::Read,
                kind: std::io::ErrorKind::NotFound,
                ..
            }
        ),
        "missing final path should be reported instead of reading temp content: {error:?}"
    );
}

#[test]
fn read_reports_corruption_with_artifact_positions() {
    let root = TestArtifactRoot::new();
    let utf8_path = PublishedArtifactPath::new("bad-utf8.json").expect("valid path");
    fs::write(root.path().join(utf8_path.as_str()), [0xff]).expect("bad utf8 fixture");
    let error = read_published_artifact(
        root.path(),
        &utf8_path,
        PublishedArtifactReadOptions::default(),
    )
    .expect_err("invalid UTF-8 must fail");
    assert!(
        matches!(
            error,
            StoreIoError::InvalidUtf8 {
                location: super::ArtifactTextLocation {
                    byte_offset: 0,
                    line: 1,
                    column: 1
                },
                ..
            }
        ),
        "invalid UTF-8 should carry first byte location: {error:?}"
    );

    let malformed_path = PublishedArtifactPath::new("malformed.json").expect("valid path");
    fs::write(root.path().join(malformed_path.as_str()), b"{\"a\":\n").expect("malformed fixture");
    let error = read_published_artifact(
        root.path(),
        &malformed_path,
        PublishedArtifactReadOptions::default(),
    )
    .expect_err("malformed JSON must fail");
    assert!(
        matches!(
            error,
            StoreIoError::CorruptCanonicalJson {
                location: super::ArtifactTextLocation {
                    byte_offset: 5,
                    line: 1,
                    column: 6
                },
                ..
            }
        ),
        "malformed JSON should include byte/line/column: {error:?}"
    );
}

#[test]
fn read_rejects_duplicate_keys_and_noncanonical_spelling() {
    let root = TestArtifactRoot::new();
    let duplicate_path = PublishedArtifactPath::new("duplicate.json").expect("valid path");
    fs::write(
        root.path().join(duplicate_path.as_str()),
        b"{\"a\":1,\"a\":2}\n",
    )
    .expect("duplicate fixture");
    let error = read_published_artifact(
        root.path(),
        &duplicate_path,
        PublishedArtifactReadOptions::default(),
    )
    .expect_err("duplicate object key must fail");
    assert!(
        matches!(error, StoreIoError::CorruptCanonicalJson { ref reason, .. } if reason.contains("duplicate object key")),
        "duplicate key should be a positioned canonical JSON error: {error:?}"
    );

    let unsorted_path = PublishedArtifactPath::new("unsorted.json").expect("valid path");
    fs::write(
        root.path().join(unsorted_path.as_str()),
        b"{\"b\":1,\"a\":2}\n",
    )
    .expect("unsorted fixture");
    let error = read_published_artifact(
        root.path(),
        &unsorted_path,
        PublishedArtifactReadOptions::default(),
    )
    .expect_err("unsorted canonical JSON must fail");
    assert!(
        matches!(error, StoreIoError::NonCanonicalJson { .. }),
        "noncanonical key order should fail after parsing: {error:?}"
    );
}

#[test]
fn expected_hash_mismatch_and_non_artifact_domains_are_rejected() {
    let root = TestArtifactRoot::new();
    let path = PublishedArtifactPath::new("alpha.json").expect("valid path");
    let value = CanonicalJson::object([("schema_version", CanonicalJson::string("1.0"))])
        .expect("unique keys");
    let domain = artifact_hash_domain("store-test", SchemaVersion::new(1, 0));
    write_published_artifact(root.path(), &path, &value, &domain, &[]).expect("write");

    let other_value = CanonicalJson::object([("schema_version", CanonicalJson::string("1.1"))])
        .expect("unique keys");
    let wrong_hash = domain.hash(&other_value, &[]);
    let error = read_published_artifact(
        root.path(),
        &path,
        PublishedArtifactReadOptions {
            artifact_hash_domain: Some(&domain),
            hash_excluded_paths: &[],
            expected_artifact_hash: Some(wrong_hash),
        },
    )
    .expect_err("hash mismatch must fail");
    assert!(matches!(error, StoreIoError::ArtifactHashMismatch { .. }));

    let interface_domain =
        CanonicalHashDomain::new(HashClass::Interface, "store-test", SchemaVersion::new(1, 0));
    let error = write_published_artifact(root.path(), &path, &value, &interface_domain, &[])
        .expect_err("non-artifact domain must fail");
    assert!(matches!(
        error,
        StoreIoError::NonArtifactHashDomain {
            class: HashClass::Interface
        }
    ));

    let error = read_published_artifact(
        root.path(),
        &path,
        PublishedArtifactReadOptions {
            artifact_hash_domain: Some(&interface_domain),
            hash_excluded_paths: &[],
            expected_artifact_hash: None,
        },
    )
    .expect_err("read with non-artifact domain must fail");
    assert!(matches!(
        error,
        StoreIoError::NonArtifactHashDomain {
            class: HashClass::Interface
        }
    ));

    let error = read_published_artifact(
        root.path(),
        &path,
        PublishedArtifactReadOptions {
            artifact_hash_domain: None,
            hash_excluded_paths: &[],
            expected_artifact_hash: Some(domain.hash(&value, &[])),
        },
    )
    .expect_err("expected hash without domain must fail");
    assert!(matches!(error, StoreIoError::MissingHashDomain { .. }));
}

#[cfg(unix)]
#[test]
fn write_rejects_parent_symlink_escape() {
    use std::os::unix::fs::symlink;

    let root = TestArtifactRoot::new();
    let outside = TestArtifactRoot::new();
    symlink(outside.path(), root.path().join("escape")).expect("parent symlink");
    let path = PublishedArtifactPath::new("escape/sub/out.json").expect("valid lexical path");
    let value = CanonicalJson::object([("schema_version", CanonicalJson::string("1.0"))])
        .expect("unique keys");
    let domain = artifact_hash_domain("store-test", SchemaVersion::new(1, 0));

    let error = write_published_artifact(root.path(), &path, &value, &domain, &[])
        .expect_err("parent symlink escape must fail");

    assert!(matches!(
        error,
        StoreIoError::Path {
            reason: PublishedPathError::RootEscape,
            ..
        }
    ));
    assert!(
        !outside.path().join("sub").exists(),
        "write validation must reject ancestor symlink before creating directories outside root"
    );
}

#[cfg(unix)]
#[test]
fn read_rejects_final_symlink_escape_before_following_it() {
    use std::os::unix::fs::symlink;

    let root = TestArtifactRoot::new();
    let outside = TestArtifactRoot::new();
    let target = outside.path().join("secret.json");
    fs::write(&target, b"{\"schema_version\":\"1.0\"}\n").expect("outside target");
    symlink(&target, root.path().join("link.json")).expect("final symlink");

    let path = PublishedArtifactPath::new("link.json").expect("valid lexical path");
    let error =
        read_published_artifact(root.path(), &path, PublishedArtifactReadOptions::default())
            .expect_err("final symlink must be rejected before read");

    assert!(matches!(
        error,
        StoreIoError::Path {
            reason: PublishedPathError::SymlinkEscape,
            ..
        }
    ));
}

#[cfg(unix)]
#[test]
fn read_rejects_ancestor_symlink_escape() {
    use std::os::unix::fs::symlink;

    let root = TestArtifactRoot::new();
    let outside = TestArtifactRoot::new();
    fs::write(
        outside.path().join("out.json"),
        b"{\"schema_version\":\"1.0\"}\n",
    )
    .expect("outside artifact");
    symlink(outside.path(), root.path().join("escape")).expect("ancestor symlink");

    let path = PublishedArtifactPath::new("escape/out.json").expect("valid lexical path");
    let error =
        read_published_artifact(root.path(), &path, PublishedArtifactReadOptions::default())
            .expect_err("ancestor symlink escape must be rejected");

    assert!(matches!(
        error,
        StoreIoError::Path {
            reason: PublishedPathError::RootEscape,
            ..
        }
    ));
}

#[test]
fn schema_version_checks_detect_mismatches() {
    let support = SchemaVersionSupport::new("store-test", 1, 2, MinorVersionPolicy::UpToSupported);

    assert_eq!(
        support.check(Some("1.2")).expect("supported version"),
        SchemaVersion::new(1, 2)
    );
    assert!(matches!(
        support.check(None),
        Err(SchemaVersionError::Missing { .. })
    ));
    assert!(matches!(
        support.check(Some("1")),
        Err(SchemaVersionError::Malformed { .. })
    ));
    assert!(matches!(
        support.check(Some("2.0")),
        Err(SchemaVersionError::MajorMismatch { .. })
    ));
    assert!(matches!(
        support.check(Some("0.9")),
        Err(SchemaVersionError::MajorMismatch { .. })
    ));
    assert!(matches!(
        support.check(Some("1.3")),
        Err(SchemaVersionError::MinorTooNew { .. })
    ));
}

#[test]
fn schema_version_policy_can_allow_newer_minor_versions() {
    let support = SchemaVersionSupport::new("store-test", 1, 2, MinorVersionPolicy::AllowNewer);

    assert_eq!(
        support
            .check(Some("1.99"))
            .expect("schema declared newer-minor compatibility"),
        SchemaVersion::new(1, 99)
    );
}

#[test]
fn schema_version_errors_carry_supported_range_and_artifact_path() {
    let support = SchemaVersionSupport::new("store-test", 1, 2, MinorVersionPolicy::UpToSupported);

    assert_eq!(support.supported_range(), "1.0..=1.2");
    let error = support
        .check_at_path(Some("1.3"), "build/alpha.mizir.json")
        .expect_err("newer minor should be rejected");

    let SchemaVersionError::MinorTooNew {
        context,
        supported,
        actual,
        actual_version,
    } = &error
    else {
        panic!("expected minor-too-new error");
    };
    assert_eq!(context.family(), "store-test");
    assert_eq!(context.supported_range(), "1.0..=1.2");
    assert_eq!(context.artifact_path(), Some("build/alpha.mizir.json"));
    assert_eq!(*supported, 2);
    assert_eq!(*actual, 3);
    assert_eq!(*actual_version, SchemaVersion::new(1, 3));
    assert!(error.to_string().contains("build/alpha.mizir.json"));
    assert!(error.to_string().contains("1.3"));
    assert!(error.to_string().contains("1.0..=1.2"));
}

#[test]
fn hash_domains_are_separated() {
    let version = SchemaVersion::new(1, 0);
    let value =
        CanonicalJson::object([("stable", CanonicalJson::string("same"))]).expect("unique keys");
    let classes = [
        HashClass::Interface,
        HashClass::Implementation,
        HashClass::Diagnostic,
        HashClass::Artifact,
    ];

    for (left_index, left_class) in classes.iter().enumerate() {
        let left = CanonicalHashDomain::new(*left_class, "store-test", version);
        for right_class in classes.iter().skip(left_index + 1) {
            let right = CanonicalHashDomain::new(*right_class, "store-test", version);
            assert_ne!(left.hash(&value, &[]), right.hash(&value, &[]));
            assert_ne!(left.hash_input(&value, &[]), right.hash_input(&value, &[]));
        }
    }
}

#[test]
fn hash_frame_includes_schema_family_and_version() {
    let value =
        CanonicalJson::object([("stable", CanonicalJson::string("same"))]).expect("unique keys");
    let baseline =
        CanonicalHashDomain::new(HashClass::Interface, "store-test", SchemaVersion::new(1, 0));
    let other_family = CanonicalHashDomain::new(
        HashClass::Interface,
        "other-store-test",
        SchemaVersion::new(1, 0),
    );
    let other_version =
        CanonicalHashDomain::new(HashClass::Interface, "store-test", SchemaVersion::new(1, 1));

    assert_ne!(
        baseline.hash_input(&value, &[]),
        other_family.hash_input(&value, &[])
    );
    assert_ne!(baseline.hash(&value, &[]), other_family.hash(&value, &[]));
    assert_ne!(
        baseline.hash_input(&value, &[]),
        other_version.hash_input(&value, &[])
    );
    assert_ne!(baseline.hash(&value, &[]), other_version.hash(&value, &[]));
}

#[test]
fn hash_excluded_fields_do_not_affect_hashes() {
    let baseline = CanonicalJson::object([
        ("stable", CanonicalJson::string("same")),
        ("verified_at", CanonicalJson::string("2026-01-01T00:00:00Z")),
    ])
    .expect("unique keys");
    let changed_local = CanonicalJson::object([
        ("stable", CanonicalJson::string("same")),
        ("verified_at", CanonicalJson::string("2026-01-02T00:00:00Z")),
    ])
    .expect("unique keys");
    let domain = CanonicalHashDomain::new(
        HashClass::Implementation,
        "store-test",
        SchemaVersion::new(1, 0),
    );
    let excluded = [FieldPath::new(["verified_at"]).expect("non-empty path")];

    assert_ne!(
        domain.hash(&baseline, &[]),
        domain.hash(&changed_local, &[])
    );
    assert_eq!(
        domain.hash(&baseline, &excluded),
        domain.hash(&changed_local, &excluded)
    );
}

#[test]
fn hash_exclusion_paths_ignore_absent_paths_and_parent_paths_win() {
    let value = CanonicalJson::object([
        (
            "local",
            CanonicalJson::object([
                ("verified_at", CanonicalJson::string("now")),
                ("session", CanonicalJson::string("local")),
            ])
            .expect("unique nested keys"),
        ),
        ("stable", CanonicalJson::string("same")),
    ])
    .expect("unique keys");
    let parent_only = [FieldPath::new(["local"]).expect("non-empty path")];
    let parent_and_child = [
        FieldPath::new(["local"]).expect("non-empty path"),
        FieldPath::new(["local", "verified_at"]).expect("non-empty path"),
        FieldPath::new(["missing"]).expect("non-empty path"),
    ];
    let domain =
        CanonicalHashDomain::new(HashClass::Artifact, "store-test", SchemaVersion::new(1, 0));

    assert_eq!(
        domain.hash_input(&value, &parent_only),
        domain.hash_input(&value, &parent_and_child)
    );
}

#[test]
fn hash_exclusion_paths_remove_nested_child_fields_only() {
    let first = CanonicalJson::object([
        (
            "local",
            CanonicalJson::object([
                ("verified_at", CanonicalJson::string("now")),
                ("session", CanonicalJson::string("same-session")),
            ])
            .expect("unique nested keys"),
        ),
        ("stable", CanonicalJson::string("same")),
    ])
    .expect("unique keys");
    let changed_child = CanonicalJson::object([
        (
            "local",
            CanonicalJson::object([
                ("verified_at", CanonicalJson::string("later")),
                ("session", CanonicalJson::string("same-session")),
            ])
            .expect("unique nested keys"),
        ),
        ("stable", CanonicalJson::string("same")),
    ])
    .expect("unique keys");
    let changed_sibling = CanonicalJson::object([
        (
            "local",
            CanonicalJson::object([
                ("verified_at", CanonicalJson::string("later")),
                ("session", CanonicalJson::string("different-session")),
            ])
            .expect("unique nested keys"),
        ),
        ("stable", CanonicalJson::string("same")),
    ])
    .expect("unique keys");
    let domain =
        CanonicalHashDomain::new(HashClass::Artifact, "store-test", SchemaVersion::new(1, 0));
    let excluded_child = [FieldPath::new(["local", "verified_at"]).expect("non-empty path")];

    assert_eq!(
        domain.hash(&first, &excluded_child),
        domain.hash(&changed_child, &excluded_child)
    );
    assert_ne!(
        domain.hash(&first, &excluded_child),
        domain.hash(&changed_sibling, &excluded_child)
    );
}

#[test]
fn hash_exclusion_paths_do_not_traverse_arrays() {
    let value = CanonicalJson::object([(
        "items",
        CanonicalJson::array([CanonicalJson::object([(
            "verified_at",
            CanonicalJson::string("local"),
        )])
        .expect("unique nested keys")]),
    )])
    .expect("unique keys");
    let domain =
        CanonicalHashDomain::new(HashClass::Artifact, "store-test", SchemaVersion::new(1, 0));
    let attempted_array_path = [FieldPath::new(["items", "verified_at"]).expect("non-empty path")];

    assert_eq!(
        domain.hash_input(&value, &[]),
        domain.hash_input(&value, &attempted_array_path)
    );
}

struct TestArtifactRoot {
    path: PathBuf,
}

impl TestArtifactRoot {
    fn new() -> Self {
        let root = Self::fresh_path();
        fs::create_dir_all(&root).expect("test artifact root");
        Self { path: root }
    }

    fn new_removed() -> Self {
        let root = Self::fresh_path();
        let _ = fs::remove_dir_all(&root);
        Self { path: root }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn fresh_path() -> PathBuf {
        let counter = TEST_ROOT_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "mizar-artifact-store-test-{}-{counter}",
            std::process::id()
        ))
    }
}

impl Drop for TestArtifactRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn canonical_bytes_parse_matches_literal_value_and_published_read() {
    let literal =
        "{\"a\":[null,true,-7,{\"日本語\":\"雪\\n\\u001f\"}],\"z\":\"quote:\\\" slash:\\\\\"}\n";
    let expected = CanonicalJson::object([
        (
            "a",
            CanonicalJson::array([
                CanonicalJson::Null,
                CanonicalJson::Bool(true),
                CanonicalJson::Integer(-7),
                CanonicalJson::object([("日本語", CanonicalJson::string("雪\n\u{1f}"))]).unwrap(),
            ]),
        ),
        ("z", CanonicalJson::string("quote:\" slash:\\")),
    ])
    .unwrap();
    let parsed =
        super::parse_canonical_json_bytes(literal.as_bytes(), "../not-a-file/memory").unwrap();
    assert_eq!(parsed, expected);
    assert_eq!(canonical_json_string(&parsed), literal);
    let root = TestArtifactRoot::new();
    let path = PublishedArtifactPath::new("value.json").unwrap();
    write_published_artifact(
        root.path(),
        &path,
        &expected,
        &artifact_hash_domain("bytes-parse-test", SchemaVersion::new(1, 0)),
        &[],
    )
    .unwrap();
    assert_eq!(
        fs::read(root.path().join(path.as_str())).unwrap(),
        super::canonical_binary_bytes(&expected).unwrap()
    );
    let read = read_published_artifact(root.path(), &path, PublishedArtifactReadOptions::default())
        .unwrap();
    assert_eq!(
        super::parse_canonical_json_bytes(literal.as_bytes(), path.as_str()).unwrap(),
        read.value
    );
}

#[test]
fn canonical_bytes_parse_preserves_positioned_read_errors() {
    let root = TestArtifactRoot::new();
    let path = PublishedArtifactPath::new("invalid.json").unwrap();
    for bytes in [
        b"\n\xff".as_slice(),
        b"{\"a\":\n",
        b"{\"a\":1,\"a\":2}\n",
        b"{\"b\":1,\"a\":2}\n",
    ] {
        fs::write(root.path().join(path.as_str()), bytes).unwrap();
        let read =
            read_published_artifact(root.path(), &path, PublishedArtifactReadOptions::default())
                .unwrap_err();
        let parsed = super::parse_canonical_json_bytes(bytes, path.as_str()).unwrap_err();
        assert_eq!(parsed, read);
        if bytes == b"\n\xff" {
            assert_eq!(
                parsed,
                StoreIoError::InvalidUtf8 {
                    path: path.as_str().to_owned(),
                    location: super::ArtifactTextLocation {
                        byte_offset: 1,
                        line: 2,
                        column: 1
                    },
                }
            );
        }
    }
    assert!(matches!(
        super::parse_canonical_json_bytes(b"\xff", "../diagnostic-only").unwrap_err(),
        StoreIoError::InvalidUtf8 { path, .. } if path == "../diagnostic-only"
    ));
}

#[test]
fn hash_frames_match_independent_canonical_variant_and_byte_length_oracles() {
    let controls: String = (0_u8..32).map(char::from).collect();
    let variants = CanonicalJson::array([
        CanonicalJson::null(),
        CanonicalJson::bool(false),
        CanonicalJson::bool(true),
        CanonicalJson::integer(i64::MIN),
        CanonicalJson::integer(i64::MAX),
        CanonicalJson::string(format!("{controls}\"\\/雪é🦀")),
        CanonicalJson::array([]),
        CanonicalJson::object([] as [(&str, CanonicalJson); 0]).unwrap(),
        CanonicalJson::array([CanonicalJson::integer(0)]),
        CanonicalJson::object([
            ("雪", CanonicalJson::integer(2)),
            ("a", CanonicalJson::integer(1)),
        ])
        .unwrap(),
    ]);
    let mut cases = vec![(variants, concat!(
        "[null,false,true,-9223372036854775808,9223372036854775807,\"",
        "\\u0000\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007\\b\\t\\n\\u000b\\f\\r\\u000e\\u000f",
        "\\u0010\\u0011\\u0012\\u0013\\u0014\\u0015\\u0016\\u0017\\u0018\\u0019\\u001a\\u001b\\u001c\\u001d\\u001e\\u001f",
        "\\\"\\\\/雪é🦀\",[],{},[0],{\"a\":1,\"雪\":2}]\n",
    ).to_owned())];
    for byte_length in [9, 10, 99, 100, 999, 1000] {
        let text = "x".repeat(byte_length - 3);
        cases.push((CanonicalJson::string(&text), format!("\"{text}\"\n")));
    }
    let domain =
        CanonicalHashDomain::new(HashClass::Artifact, "store-test", SchemaVersion::new(1, 0));
    let absent = [FieldPath::new(["a"]).unwrap()];
    for (value, json) in cases {
        let expected = format!(
            concat!(
                "frame:28:mizar-artifact/hash-frame/v1\n",
                "construction:43:mizar-artifact/artifact-framed-hash-text/v1\n",
                "class:8:artifact\nschema-family:10:store-test\nschema-version:3:1.0\n",
                "canonical-json:{}:{}\n",
            ),
            json.len(),
            json
        );
        assert_eq!(canonical_json_string(&value), json);
        for excluded in [&[][..], &absent[..]] {
            assert_eq!(domain.hash_input(&value, excluded), expected);
            assert_eq!(
                domain.hash(&value, excluded),
                mizar_session::hash_text(&expected)
            );
        }
    }
}

#[test]
fn hash_frames_match_independent_exclusion_oracles_without_mutating_input() {
    let value = CanonicalJson::object([
        (
            "array",
            CanonicalJson::array([
                CanonicalJson::object([("drop", CanonicalJson::integer(1))]).unwrap()
            ]),
        ),
        (
            "local",
            CanonicalJson::object([
                ("drop", CanonicalJson::string("雪")),
                ("keep", CanonicalJson::integer(2)),
            ])
            .unwrap(),
        ),
        ("scalar", CanonicalJson::integer(3)),
    ])
    .unwrap();
    let original = value.clone();
    let cases: &[(&[&[&str]], &str)] = &[
        (
            &[
                &["array", "drop"],
                &["scalar", "child"],
                &["missing", "child"],
            ],
            "{\"array\":[{\"drop\":1}],\"local\":{\"drop\":\"雪\",\"keep\":2},\"scalar\":3}\n",
        ),
        (
            &[&["local", "drop"]],
            "{\"array\":[{\"drop\":1}],\"local\":{\"keep\":2},\"scalar\":3}\n",
        ),
        (
            &[
                &["local", "drop"],
                &["local", "drop"],
                &["local", "absent"],
                &["missing"],
            ],
            "{\"array\":[{\"drop\":1}],\"local\":{\"keep\":2},\"scalar\":3}\n",
        ),
        (
            &[&["local", "drop"], &["local"], &["local", "keep"]],
            "{\"array\":[{\"drop\":1}],\"scalar\":3}\n",
        ),
        (
            &[&["local", "drop"], &["local", "keep"]],
            "{\"array\":[{\"drop\":1}],\"local\":{},\"scalar\":3}\n",
        ),
        (&[&["array"], &["local"], &["scalar"]], "{}\n"),
    ];
    let domain =
        CanonicalHashDomain::new(HashClass::Artifact, "store-test", SchemaVersion::new(1, 0));
    for (paths, json) in cases {
        let excluded: Vec<_> = paths
            .iter()
            .map(|path| FieldPath::new(path.iter().copied()).unwrap())
            .collect();
        let expected = format!(
            concat!(
                "frame:28:mizar-artifact/hash-frame/v1\n",
                "construction:43:mizar-artifact/artifact-framed-hash-text/v1\n",
                "class:8:artifact\nschema-family:10:store-test\nschema-version:3:1.0\n",
                "canonical-json:{}:{}\n",
            ),
            json.len(),
            json
        );
        assert_eq!(domain.hash_input(&value, &excluded), expected);
        assert_eq!(
            domain.hash(&value, &excluded),
            mizar_session::hash_text(&expected)
        );
        assert_eq!(value, original);
    }
}

fn independent_binary_envelope(payload: &[u8]) -> Vec<u8> {
    let mut bytes =
        b"MIZBIN\0\0\x01\0\0\0\x01\0\0\0\x01\0\0\0\x01\0\0\0\x48\0\0\0\0\0\0\0".to_vec();
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    let mut integrity = mizar_session::domain_hasher("mizar-artifact/binary-integrity/v1");
    integrity.update(&bytes);
    integrity.update(payload);
    bytes.extend_from_slice(integrity.finalize().as_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

#[test]
fn canonical_binary_matches_independent_vector_and_geometric_round_trips() {
    let json = "[null,false,true,-7,\"雪\\n\\u001f\",[],{\"a\":[1]}]\n";
    let value = super::parse_canonical_json_bytes(json.as_bytes(), "vector").unwrap();
    let mut payload = b"\x05\x07\0\0\0\0\0\0\0\x00\x01\x02\x03\xf9\xff\xff\xff\xff\xff\xff\xff\x04\x05\0\0\0\0\0\0\0".to_vec();
    payload.extend_from_slice("雪\n\u{1f}".as_bytes());
    payload.extend_from_slice(b"\x05\0\0\0\0\0\0\0\0\x06\x01\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0a\x05\x01\0\0\0\0\0\0\0\x03\x01\0\0\0\0\0\0\0");
    let expected = independent_binary_envelope(&payload);
    assert_eq!(
        super::parse_artifact_bytes(&expected, "vector").unwrap(),
        value
    );
    assert_eq!(canonical_json_string(&value), json);

    let domain = artifact_hash_domain("binary-vector", SchemaVersion::new(1, 0));
    for length in [0, 1, 2, 4, 8, 16, 64, 256, 1024] {
        let value = CanonicalJson::array([
            value.clone(),
            CanonicalJson::string("雪\n".repeat(length)),
            CanonicalJson::integer(i64::MIN),
            CanonicalJson::integer(i64::MAX),
        ]);
        let json = super::canonical_json_bytes(&value);
        let binary = super::canonical_binary_bytes(&value).unwrap();
        assert_eq!(binary, super::canonical_binary_bytes(&value).unwrap());
        let decoded = super::parse_artifact_bytes(&binary, "geometry").unwrap();
        assert_eq!(decoded, value);
        assert_eq!(super::canonical_json_bytes(&decoded), json);
        assert_eq!(domain.hash(&decoded, &[]), domain.hash(&value, &[]));
    }
}

#[test]
fn canonical_binary_refuses_corrupt_framing_and_integrity_without_json_fallback() {
    let valid = independent_binary_envelope(&[0]);
    for length in 8..valid.len() {
        assert!(matches!(
            super::parse_artifact_bytes(&valid[..length], "truncated"),
            Err(StoreIoError::CorruptCanonicalBinary { .. })
        ));
    }
    for offset in [8, 12, 16, 20, 24, 32, 40, 72] {
        let mut corrupt = valid.clone();
        corrupt[offset] ^= 1;
        if offset < 40 {
            let mut integrity = mizar_session::domain_hasher("mizar-artifact/binary-integrity/v1");
            integrity.update(&corrupt[..40]);
            integrity.update(&corrupt[72..]);
            corrupt[40..72].copy_from_slice(integrity.finalize().as_bytes());
        }
        assert!(
            matches!(
                super::parse_artifact_bytes(&corrupt, "changed"),
                Err(StoreIoError::CorruptCanonicalBinary { .. })
            ),
            "changed byte {offset}"
        );
    }
    let mut overflow = valid.clone();
    overflow[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
    let mut trailing = valid;
    trailing.extend_from_slice(b"{\"schema_version\":\"1.0\"}\n");
    for corrupt in [overflow, trailing] {
        assert!(matches!(
            super::parse_artifact_bytes(&corrupt, "corrupt"),
            Err(StoreIoError::CorruptCanonicalBinary { .. })
        ));
    }
}

#[test]
fn canonical_binary_refuses_rehashed_invalid_values_and_bounds_depth() {
    let duplicate = b"\x06\x02\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0a\0\x01\0\0\0\0\0\0\0a\0".to_vec();
    let mut unsorted = duplicate.clone();
    unsorted[17] = b'z';
    for payload in [
        vec![7],
        b"\x04\x01\0\0\0\0\0\0\0\xff".to_vec(),
        duplicate,
        unsorted,
        b"\x05\xff\xff\xff\xff\xff\xff\xff\xff".to_vec(),
        b"\x06\xff\xff\xff\xff\xff\xff\xff\xff".to_vec(),
        b"\x04\xff\xff\xff\xff\xff\xff\xff\xff".to_vec(),
        vec![0, 0],
    ] {
        let bytes = independent_binary_envelope(&payload);
        assert!(matches!(
            super::parse_artifact_bytes(&bytes, "invalid-value"),
            Err(StoreIoError::CorruptCanonicalBinary { .. })
        ));
    }
    let root = TestArtifactRoot::new();
    let path = PublishedArtifactPath::new("bounded.json").unwrap();
    let domain = artifact_hash_domain("binary-depth", SchemaVersion::new(1, 0));
    let published =
        write_published_artifact(root.path(), &path, &CanonicalJson::null(), &domain, &[]).unwrap();
    let original_bytes = fs::read(root.path().join(path.as_str())).unwrap();
    for depth in [128, 129] {
        let mut payload = b"\x05\x01\0\0\0\0\0\0\0".repeat(depth);
        payload.push(0);
        let bytes = independent_binary_envelope(&payload);
        let decoded = super::parse_artifact_bytes(&bytes, "depth");
        let mut value = CanonicalJson::null();
        for _ in 0..depth {
            value = CanonicalJson::array([value]);
        }
        if depth == 128 {
            assert_eq!(decoded.unwrap(), value);
            let encoded = super::canonical_binary_bytes(&value).unwrap();
            assert_eq!(
                super::parse_artifact_bytes(&encoded, "depth").unwrap(),
                value
            );
        } else {
            assert!(matches!(
                decoded,
                Err(StoreIoError::CorruptCanonicalBinary { .. })
            ));
            assert!(super::canonical_binary_bytes(&value).is_err());
            assert!(write_published_artifact(root.path(), &path, &value, &domain, &[]).is_err());
            assert_eq!(
                fs::read(root.path().join(path.as_str())).unwrap(),
                original_bytes
            );
            let preserved = read_published_artifact(
                root.path(),
                &path,
                PublishedArtifactReadOptions {
                    artifact_hash_domain: Some(&domain),
                    hash_excluded_paths: &[],
                    expected_artifact_hash: Some(published.artifact_hash),
                },
            )
            .unwrap();
            assert_eq!(preserved.value, CanonicalJson::null());
            assert_eq!(preserved.artifact_hash, Some(published.artifact_hash));
        }
    }
}

#[test]
fn canonical_binary_dispatch_preserves_legacy_json_and_logical_version_checks() {
    let legacy = b"{\"schema_version\":\"2.0\",\"value\":false}\n";
    let value = super::parse_canonical_json_bytes(legacy, "legacy.json").unwrap();
    let binary = super::canonical_binary_bytes(&value).unwrap();
    assert_eq!(
        super::parse_artifact_bytes(legacy, "legacy.json").unwrap(),
        value
    );
    let decoded = super::parse_artifact_bytes(&binary, "legacy.json").unwrap();
    assert_eq!(decoded, value);
    assert_eq!(super::canonical_json_bytes(&decoded), legacy);
    assert!(super::parse_canonical_json_bytes(&binary, "binary").is_err());
    let support = SchemaVersionSupport::new("store-test", 1, 0, MinorVersionPolicy::UpToSupported);
    let CanonicalJson::Object(fields) = decoded else {
        panic!("expected decoded schema object");
    };
    let Some(CanonicalJson::String(version)) = fields.get("schema_version") else {
        panic!("expected decoded schema version");
    };
    assert!(matches!(
        support.check(Some(version)),
        Err(SchemaVersionError::MajorMismatch { .. })
    ));
}

fn independent_v2_envelope(payload: &[u8], flags: u32) -> Vec<u8> {
    let mut bytes = b"MIZBIN\0\0".to_vec();
    for field in [2_u32, 1, 1, flags] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    bytes.extend_from_slice(&72_u64.to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    let mut integrity = mizar_session::domain_hasher("mizar-artifact/binary-integrity/v2");
    integrity.update(&bytes);
    integrity.update(payload);
    bytes.extend_from_slice(integrity.finalize().as_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

fn independent_v2_plain(expanded: u64, body: &[u8]) -> Vec<u8> {
    let mut payload = expanded.to_le_bytes().to_vec();
    payload.extend_from_slice(body);
    independent_v2_envelope(&payload, 1)
}

fn independent_leb128(mut value: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    loop {
        let byte = (value & 127) as u8;
        value >>= 7;
        bytes.push(byte | if value == 0 { 0 } else { 128 });
        if value == 0 {
            return bytes;
        }
    }
}

#[test]
fn compact_binary_matches_independent_tables_and_preserves_semantic_hashes() {
    let hash = "0123456789abcdef".repeat(4);
    let object = CanonicalJson::object([("same", CanonicalJson::string("same"))]).unwrap();
    let value = CanonicalJson::array([
        CanonicalJson::string("same"),
        CanonicalJson::string("same"),
        object.clone(),
        object,
        CanonicalJson::integer(i64::MIN),
        CanonicalJson::integer(i64::MAX),
        CanonicalJson::string(&hash),
        CanonicalJson::string("雪"),
        CanonicalJson::null(),
        CanonicalJson::bool(false),
        CanonicalJson::bool(true),
    ]);
    // Text IDs follow first encounter; nodes follow first postorder encounter.
    let mut body = b"\x03\x00\x04same\x01".to_vec();
    body.extend_from_slice(&[0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef].repeat(4));
    body.extend_from_slice(b"\x00\x03");
    body.extend_from_slice("雪".as_bytes());
    body.extend_from_slice(b"\x0a\x04\x00\x06\x01\x00\x00\x03");
    body.extend_from_slice(&independent_leb128(u64::MAX));
    body.push(3);
    body.extend_from_slice(&independent_leb128(u64::MAX - 1));
    body.extend_from_slice(
        b"\x04\x01\x04\x02\x00\x01\x02\x05\x0b\x00\x00\x01\x01\x02\x03\x04\x05\x06\x07\x08",
    );
    let expected = independent_v2_plain(209, &body);
    assert_eq!(super::canonical_binary_bytes(&value).unwrap(), expected);
    let decoded = super::parse_artifact_bytes(&expected, "compact-vector").unwrap();
    assert_eq!(decoded, value);
    let json = format!(
        "[\"same\",\"same\",{{\"same\":\"same\"}},{{\"same\":\"same\"}},{},{},\"{}\",\"雪\",null,false,true]\n",
        i64::MIN,
        i64::MAX,
        hash
    );
    assert_eq!(super::canonical_json_bytes(&decoded), json.as_bytes());
    let domain = artifact_hash_domain("compact-vector", SchemaVersion::new(1, 0));
    let legacy = super::parse_artifact_bytes(json.as_bytes(), "legacy").unwrap();
    assert_eq!(domain.hash(&decoded, &[]), domain.hash(&legacy, &[]));
    assert_eq!(super::canonical_binary_bytes(&decoded).unwrap(), expected);
}

#[test]
fn compact_binary_refuses_rehashed_descriptor_and_reference_corruption() {
    let mut excessive_texts = independent_leb128(1_000_001);
    excessive_texts.extend_from_slice(&vec![0; 2 * 1_000_001]);
    excessive_texts.extend_from_slice(&[1, 0]);
    let mut excessive_nodes = vec![0];
    excessive_nodes.extend_from_slice(&independent_leb128(1_000_001));
    excessive_nodes.extend_from_slice(&vec![0; 1_000_001]);
    let mut overflowing_varint = vec![0xff; 9];
    overflowing_varint.push(2);
    for body in [
        vec![0x80, 0, 1, 0], // Nonminimal text count.
        vec![0x80; 11],      // Unterminated varint.
        overflowing_varint,
        excessive_texts,
        excessive_nodes,
        vec![1, 0, 1, 0xff, 1, 0], // Invalid UTF-8.
        vec![1, 2, 1, 0],          // Unknown text tag.
        vec![0, 1, 7],             // Unknown node tag.
        vec![0, 1, 3, 0x80, 0],    // Nonminimal integer.
        vec![0, 1, 4, 0],          // Dangling text reference.
        vec![0, 1, 5, 1, 0],       // Self/cyclic reference.
        vec![0, 2, 5, 1, 1, 0],    // Forward reference.
        vec![0, 2, 0, 5, 1, 2],    // Dangling node reference.
        vec![0, 1, 0, 0],          // Trailing payload.
        vec![0, 0],                // No root.
    ] {
        assert!(
            matches!(
                super::parse_artifact_bytes(&independent_v2_plain(1, &body), "descriptors"),
                Err(StoreIoError::CorruptCanonicalBinary { .. })
            ),
            "accepted descriptor body of {} bytes",
            body.len()
        );
    }
    for body in [
        vec![2, 0, 1, b'z', 0, 1, b'a', 2, 0, 6, 2, 0, 0, 1, 0],
        vec![1, 0, 1, b'a', 2, 0, 6, 2, 0, 0, 0, 0],
    ] {
        assert!(matches!(
            super::parse_artifact_bytes(&independent_v2_plain(29, &body), "object-keys"),
            Err(StoreIoError::CorruptCanonicalBinary { .. })
        ));
    }
}

#[test]
fn compact_binary_checks_expansion_before_materializing_and_falls_back_to_v1() {
    // Each postorder array doubles the preceding subtree without large input.
    for height in [18_u8, 19, 24, 128, 129] {
        let doubling = height < 100;
        let mut body = vec![0];
        body.extend_from_slice(&independent_leb128(u64::from(height) + 1));
        body.push(0);
        let mut expanded = 1_u64;
        for child in 0..height {
            body.extend_from_slice(&[5, if doubling { 2 } else { 1 }]);
            body.extend_from_slice(&independent_leb128(u64::from(child)));
            if doubling {
                body.extend_from_slice(&independent_leb128(u64::from(child)));
            }
            expanded = 9 + expanded * if doubling { 2 } else { 1 };
        }
        let bytes = independent_v2_plain(expanded, &body);
        let result = super::parse_artifact_bytes(&bytes, "expansion");
        if height == 18 || height == 128 {
            assert!(result.is_ok(), "valid height {height}");
        } else {
            assert!(matches!(
                result,
                Err(StoreIoError::CorruptCanonicalBinary { .. })
            ));
        }
    }
    for expanded in [0, 2, 64 * 1024 * 1024 + 1] {
        assert!(
            super::parse_artifact_bytes(&independent_v2_plain(expanded, &[0, 1, 0]), "size")
                .is_err()
        );
    }
    // This source is only one MiB on v1 wire and exceeds v2 occurrence bounds.
    let value = CanonicalJson::array((0..1_000_000).map(|_| CanonicalJson::null()));
    let bytes = super::canonical_binary_bytes(&value).unwrap();
    assert_eq!(&bytes[8..12], &1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 72 + 9 + 1_000_000);
    assert_eq!(
        super::parse_artifact_bytes(&bytes, "fallback").unwrap(),
        value
    );
}

#[test]
fn compact_binary_refuses_framing_and_bounded_compressed_stream_corruption() {
    let valid = independent_v2_plain(1, &[0, 1, 0]);
    for length in [8, 40, 71, 72, valid.len() - 1] {
        assert!(matches!(
            super::parse_artifact_bytes(&valid[..length], "truncated-v2"),
            Err(StoreIoError::CorruptCanonicalBinary { .. })
        ));
    }
    for offset in [8, 12, 16, 20, 24, 32, 40, 72] {
        let mut corrupt = valid.clone();
        corrupt[offset] ^= 1;
        if offset < 40 {
            let mut integrity = mizar_session::domain_hasher("mizar-artifact/binary-integrity/v2");
            integrity.update(&corrupt[..40]);
            integrity.update(&corrupt[72..]);
            corrupt[40..72].copy_from_slice(integrity.finalize().as_bytes());
        }
        assert!(matches!(
            super::parse_artifact_bytes(&corrupt, "framing-v2"),
            Err(StoreIoError::CorruptCanonicalBinary { .. })
        ));
    }
    let plain = &valid[72..];
    let compressed = miniz_oxide::deflate::compress_to_vec(plain, 6);
    let mut stored = (plain.len() as u64).to_le_bytes().to_vec();
    stored.extend_from_slice(&compressed);
    assert_eq!(
        super::parse_artifact_bytes(&independent_v2_envelope(&stored, 3), "deflate").unwrap(),
        CanonicalJson::null()
    );
    let mut trailing = stored.clone();
    trailing.push(0);
    let mut truncated = stored.clone();
    truncated.pop();
    let mut invalid = stored.clone();
    invalid[8] = 7; // Reserved DEFLATE block type.
    let mut short = stored.clone();
    short[..8].copy_from_slice(&((plain.len() - 1) as u64).to_le_bytes());
    let mut long = stored.clone();
    long[..8].copy_from_slice(&((plain.len() + 1) as u64).to_le_bytes());
    let mut bomb = stored;
    bomb[..8].copy_from_slice(&(64_u64 * 1024 * 1024 + 1).to_le_bytes());
    for corrupt in [trailing, truncated, invalid, short, long, bomb] {
        assert!(matches!(
            super::parse_artifact_bytes(&independent_v2_envelope(&corrupt, 3), "deflate-corrupt"),
            Err(StoreIoError::CorruptCanonicalBinary { .. })
        ));
    }
    let mut trailing = valid;
    trailing.extend_from_slice(b"null\n");
    assert!(matches!(
        super::parse_artifact_bytes(&trailing, "no-json-retry"),
        Err(StoreIoError::CorruptCanonicalBinary { .. })
    ));
}

#[test]
fn compact_binary_publishes_only_beneficial_cold_compression_at_selected_paths() {
    let root = TestArtifactRoot::new();
    let domain = artifact_hash_domain("cold-vector", SchemaVersion::new(1, 0));
    let value = CanonicalJson::string("repeated witness provenance 雪".repeat(2048));
    let mut expected_hash = None;
    for (selected, flags) in [
        ("proof-witnesses/selected.json", 3_u32),
        ("interfaces/selected.json", 1),
        ("nested/proof-witnesses/selected.json", 1),
        ("proof-witnesses-extra/selected.json", 1),
    ] {
        let path = PublishedArtifactPath::new(selected).unwrap();
        let published = write_published_artifact(root.path(), &path, &value, &domain, &[]).unwrap();
        let bytes = fs::read(root.path().join(selected)).unwrap();
        assert_eq!(&bytes[8..12], &2_u32.to_le_bytes());
        assert_eq!(&bytes[20..24], &flags.to_le_bytes());
        if flags == 3 {
            assert!(bytes.len() < super::canonical_binary_bytes(&value).unwrap().len());
        }
        let hash = *expected_hash.get_or_insert(published.artifact_hash);
        assert_eq!(published.artifact_hash, hash);
        let options = PublishedArtifactReadOptions {
            artifact_hash_domain: Some(&domain),
            hash_excluded_paths: &[],
            expected_artifact_hash: Some(hash),
        };
        let read = read_published_artifact(root.path(), &path, options).unwrap();
        assert_eq!(read.value, value);
        assert_eq!(read.artifact_hash, Some(hash));
        let mut corrupt = bytes;
        *corrupt.last_mut().unwrap() ^= 1;
        fs::write(root.path().join(selected), corrupt).unwrap();
        assert!(matches!(
            read_published_artifact(root.path(), &path, options),
            Err(StoreIoError::CorruptCanonicalBinary { .. })
        ));
    }
    let incompressible =
        CanonicalJson::string("a7d3c19e58f026b4d06e93ab84f157c96cb2e0417a95f308d62bc48ef103d579");
    let path = PublishedArtifactPath::new("proof-witnesses/incompressible.json").unwrap();
    write_published_artifact(root.path(), &path, &incompressible, &domain, &[]).unwrap();
    let bytes = fs::read(root.path().join(path.as_str())).unwrap();
    assert_eq!(&bytes[20..24], &1_u32.to_le_bytes());
    assert_eq!(
        super::parse_artifact_bytes(&bytes, "incompressible").unwrap(),
        incompressible
    );
}
