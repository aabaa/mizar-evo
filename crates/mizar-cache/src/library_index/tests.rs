use super::*;

fn rows() -> Vec<LibraryIndexRow> {
    vec![
        LibraryIndexRow {
            origin: "a".into(),
            occurrence: 2,
            keys: vec![
                LibraryKey::Fqn("A.same".into()),
                LibraryKey::Label("same".into()),
                LibraryKey::Type("T".into()),
                LibraryKey::Symbol("s".into()),
                LibraryKey::Structure("owner:term".into()),
            ],
        },
        LibraryIndexRow {
            origin: "b".into(),
            occurrence: 1,
            keys: vec![
                LibraryKey::Fqn("B.same".into()),
                LibraryKey::Label("same".into()),
                LibraryKey::Type("U".into()),
                LibraryKey::Symbol("s".into()),
            ],
        },
        LibraryIndexRow {
            origin: "a".into(),
            occurrence: 1,
            keys: vec![LibraryKey::Fqn("A.other".into())],
        },
        LibraryIndexRow {
            origin: "a".into(),
            occurrence: 2,
            keys: vec![
                LibraryKey::Fqn("A.same".into()),
                LibraryKey::Symbol("extra".into()),
            ],
        },
    ]
}

fn identities(rows: Vec<&LibraryIndexRow>) -> Vec<(String, u64)> {
    rows.into_iter()
        .map(|row| (row.origin.clone(), row.occurrence))
        .collect()
}

#[test]
fn module_postings_equal_independent_owner_scans() {
    let started = std::time::Instant::now();
    let owner = rows();
    let setup = started.elapsed();
    let started = std::time::Instant::now();
    let segment = LibraryIndexSegment::new(CanonicalJson::Null, owner.clone());
    let build = started.elapsed();
    for visible in [
        BTreeSet::new(),
        BTreeSet::from(["a".into()]),
        BTreeSet::from(["a".into(), "b".into()]),
    ] {
        let mut keys: Vec<_> = owner.iter().flat_map(|row| row.keys.clone()).collect();
        keys.extend([
            LibraryKey::Origin("a".into()),
            LibraryKey::Origin("b".into()),
            LibraryKey::Fqn("missing".into()),
            LibraryKey::Label("missing".into()),
            LibraryKey::Type("missing".into()),
            LibraryKey::Symbol("missing".into()),
            LibraryKey::Structure("missing".into()),
        ]);
        for key in keys {
            let expected: BTreeSet<_> = owner
                .iter()
                .filter(|row| {
                    visible.contains(&row.origin)
                        && (row.keys.contains(&key)
                            || key == LibraryKey::Origin(row.origin.clone()))
                })
                .map(|row| (row.origin.clone(), row.occurrence))
                .collect();
            assert_eq!(
                identities(segment.query(&key, &visible)),
                expected.into_iter().collect::<Vec<_>>()
            );
        }
        for prefix in ["", "A.", "same", "s", "missing"] {
            let expected: BTreeSet<_> = owner
                .iter()
                .filter(|row| {
                    visible.contains(&row.origin)
                        && row.keys.iter().any(|key| match key {
                            LibraryKey::Fqn(value) | LibraryKey::Label(value) => {
                                value.starts_with(prefix)
                            }
                            _ => false,
                        })
                })
                .map(|row| (row.origin.clone(), row.occurrence))
                .collect();
            assert_eq!(
                identities(segment.prefix(prefix, &visible)),
                expected.into_iter().collect::<Vec<_>>()
            );
        }
    }
    let mut reversed = owner;
    reversed.reverse();
    assert_eq!(
        segment.encoded(),
        LibraryIndexSegment::new(CanonicalJson::Null, reversed).encoded()
    );
    let visible = BTreeSet::from(["a".into(), "b".into()]);
    let key = LibraryKey::Symbol("s".into());
    let started = std::time::Instant::now();
    for _ in 0..1_000 {
        let _ = std::hint::black_box(segment.query(&key, &visible));
    }
    let query = started.elapsed();
    let owner = rows();
    let started = std::time::Instant::now();
    for _ in 0..1_000 {
        let _ = std::hint::black_box(
            owner
                .iter()
                .filter(|row| visible.contains(&row.origin) && row.keys.contains(&key))
                .map(|row| (&row.origin, row.occurrence))
                .collect::<BTreeSet<_>>(),
        );
    }
    let exhaustive = started.elapsed();
    // This lower bound counts retained row/vector/string payloads, excluding
    // allocator bookkeeping and BTree node padding; process RSS is measured outside.
    let retained_rows = segment.rows.capacity() * std::mem::size_of::<LibraryIndexRow>()
        + segment
            .rows
            .iter()
            .map(|row| {
                row.origin.capacity()
                    + row.keys.capacity() * std::mem::size_of::<LibraryKey>()
                    + row
                        .keys
                        .iter()
                        .map(|key| match key {
                            LibraryKey::Origin(value)
                            | LibraryKey::Fqn(value)
                            | LibraryKey::Label(value)
                            | LibraryKey::Type(value)
                            | LibraryKey::Symbol(value)
                            | LibraryKey::Structure(value) => value.capacity(),
                        })
                        .sum::<usize>()
            })
            .sum::<usize>();
    let retained_postings = segment
        .postings
        .iter()
        .map(|(key, indexes)| {
            std::mem::size_of_val(key)
                + std::mem::size_of_val(indexes)
                + indexes.capacity() * std::mem::size_of::<usize>()
                + match key {
                    LibraryKey::Origin(value)
                    | LibraryKey::Fqn(value)
                    | LibraryKey::Label(value)
                    | LibraryKey::Type(value)
                    | LibraryKey::Symbol(value)
                    | LibraryKey::Structure(value) => value.capacity(),
                }
        })
        .sum::<usize>();
    eprintln!(
        "PERF-C06 cache setup={setup:?} build={build:?} query_1000={query:?} exhaustive_1000={exhaustive:?} retained_payload_lower_bound_bytes={}",
        std::mem::size_of_val(&segment) + retained_rows + retained_postings
    );
}

#[test]
fn persistent_postings_reject_incomplete_forged_stale_and_corrupt_inputs() {
    let root = std::env::temp_dir().join(format!(
        "mizar-library-index-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("cache root");
    let path = PublishedArtifactPath::new("library/module.index").expect("derived path");
    let binding = CanonicalJson::array(
        [
            "publication",
            "context",
            "schema",
            "toolchain",
            "policy",
            "dependency",
        ]
        .map(CanonicalJson::string),
    );
    let started = std::time::Instant::now();
    let (cold, warm) = LibraryIndexSegment::read_or_build(&root, &path, binding.clone(), rows());
    let cold_write = started.elapsed();
    assert!(!warm);
    let started = std::time::Instant::now();
    let (loaded, warm) = LibraryIndexSegment::read_or_build(&root, &path, binding.clone(), rows());
    let warm_load = started.elapsed();
    assert!(warm);
    assert_eq!(cold.encoded(), loaded.encoded());
    let original = cold.encoded();
    let domain = artifact_hash_domain("mizar-cache/library-index", SchemaVersion::new(1, 0));
    for variant in 0..6 {
        let mut forged = original.clone();
        let CanonicalJson::Array(fields) = &mut forged else {
            panic!("envelope")
        };
        let CanonicalJson::Array(postings) = &mut fields[3] else {
            panic!("postings")
        };
        match variant {
            0 => {
                postings.pop();
            }
            1 => {
                postings.push(postings[0].clone());
            }
            2 => {
                let CanonicalJson::Array(pair) = &mut postings[0] else {
                    panic!("pair")
                };
                pair[1] = CanonicalJson::array([CanonicalJson::string("999")]);
            }
            3 => {
                let CanonicalJson::Array(pair) = &mut postings[0] else {
                    panic!("pair")
                };
                pair[0] = key_json(&LibraryKey::Symbol("forged".into()));
            }
            4 => {
                fields[2] = CanonicalJson::Array(vec![]);
            }
            _ => fields[0] = CanonicalJson::string("mizar-cache/library-index/v999"),
        }
        write_published_artifact(&root, &path, &forged, &domain, &[])
            .expect("write forged canonical table");
        let (rebuilt, warm) =
            LibraryIndexSegment::read_or_build(&root, &path, binding.clone(), rows());
        assert!(!warm, "forged variant {variant}");
        assert_eq!(rebuilt.encoded(), original);
    }
    for index in 0..6 {
        let mut changed = binding.clone();
        let CanonicalJson::Array(fields) = &mut changed else {
            panic!("binding")
        };
        fields[index] = CanonicalJson::string("changed");
        assert!(!LibraryIndexSegment::read_or_build(&root, &path, changed, rows()).1);
        assert!(!LibraryIndexSegment::read_or_build(&root, &path, binding.clone(), rows()).1);
    }
    let complete = rows();
    assert!(
        !LibraryIndexSegment::read_or_build(&root, &path, binding.clone(), complete[..1].to_vec())
            .1
    );
    assert!(!LibraryIndexSegment::read_or_build(&root, &path, binding.clone(), complete).1);
    let disk_path = root.join(path.as_str());
    let bytes = std::fs::read(&disk_path).expect("binary bytes");
    eprintln!(
        "PERF-C06 cache cold_build_write={cold_write:?} warm_load_validate={warm_load:?} index_bytes={}",
        bytes.len()
    );
    for corrupt in [bytes[..bytes.len() / 2].to_vec(), b"corrupt".to_vec()] {
        std::fs::write(&disk_path, corrupt).expect("corrupt derived file");
        assert!(!LibraryIndexSegment::read_or_build(&root, &path, binding.clone(), rows()).1);
    }
    std::fs::remove_file(&disk_path).expect("delete derived index");
    let (rebuilt, warm) = LibraryIndexSegment::read_or_build(&root, &path, binding, rows());
    assert!(!warm);
    assert_eq!(rebuilt.encoded(), original);
    // Synthetic geometric copies keep the same skewed owner-key distribution.
    for copies in [1, 8, 64] {
        let owner: Vec<_> = (0..copies)
            .flat_map(|copy| {
                rows().into_iter().map(move |mut row| {
                    row.origin = format!("{}:{copy}", row.origin);
                    row
                })
            })
            .collect();
        let visible = owner.iter().map(|row| row.origin.clone()).collect();
        let key = LibraryKey::Symbol("s".into());
        let started = std::time::Instant::now();
        let (cold, warm) =
            LibraryIndexSegment::read_or_build(&root, &path, CanonicalJson::Null, owner.clone());
        let cold_write = started.elapsed();
        assert!(!warm);
        let started = std::time::Instant::now();
        let (loaded, warm) =
            LibraryIndexSegment::read_or_build(&root, &path, CanonicalJson::Null, owner.clone());
        let warm_load = started.elapsed();
        assert!(warm);
        let started = std::time::Instant::now();
        for _ in 0..100 {
            std::hint::black_box(loaded.query(&key, &visible));
        }
        let query = started.elapsed();
        let started = std::time::Instant::now();
        for _ in 0..100 {
            std::hint::black_box(
                owner
                    .iter()
                    .filter(|row| visible.contains(&row.origin) && row.keys.contains(&key))
                    .map(|row| (&row.origin, row.occurrence))
                    .collect::<BTreeSet<_>>(),
            );
        }
        let exhaustive = started.elapsed();
        assert_eq!(identities(loaded.query(&key, &visible)).len(), copies * 2);
        assert_eq!(loaded.encoded(), cold.encoded());
        eprintln!(
            "PERF-C06 synthetic copies={copies} cold_build_write={cold_write:?} warm_load_validate={warm_load:?} query_100={query:?} exhaustive_100={exhaustive:?} index_bytes={}",
            std::fs::metadata(&disk_path).expect("index size").len()
        );
    }
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn overlay_replacement_tombstones_misses_and_generations_preserve_sharing() {
    let baseline = Arc::new(LibraryIndexSegment::new(CanonicalJson::Null, rows()));
    let unaffected = Arc::new(LibraryIndexSegment::new(CanonicalJson::Null, vec![]));
    let modules = BTreeMap::from([
        ("owner".into(), baseline.clone()),
        ("consumer".into(), baseline.clone()),
        ("transitive".into(), baseline.clone()),
        ("unrelated".into(), unaffected.clone()),
    ]);
    let dependencies = BTreeMap::from([
        (
            "consumer".into(),
            BTreeSet::from(["owner".into(), "missing".into()]),
        ),
        ("transitive".into(), BTreeSet::from(["consumer".into()])),
    ]);
    let mut index = LibraryIndex::new(4, modules.clone(), dependencies.clone());
    let fork = index.clone();
    assert!(Arc::ptr_eq(&index.baseline, &fork.baseline));
    assert!(Arc::ptr_eq(&index.dependencies, &fork.dependencies));
    let replacement_rows = vec![LibraryIndexRow {
        origin: "edited".into(),
        occurrence: 8,
        keys: vec![LibraryKey::Fqn("A.new".into())],
    }];
    let replacement = Arc::new(LibraryIndexSegment::new(
        CanonicalJson::Null,
        replacement_rows,
    ));
    let started = std::time::Instant::now();
    assert!(index.replace(
        4,
        "owner".into(),
        Some(replacement.clone()),
        BTreeSet::new()
    ));
    eprintln!("PERF-C06 cache overlay_update={:?}", started.elapsed());
    assert!(Arc::ptr_eq(fork.segment("owner").unwrap(), &baseline));
    assert!(index.segment("consumer").is_none());
    assert!(index.segment("transitive").is_none());
    assert!(Arc::ptr_eq(
        index.segment("unrelated").expect("shared"),
        &unaffected
    ));
    let visible = BTreeSet::from(["a".into(), "b".into(), "edited".into()]);
    let clean = LibraryIndex::new(
        4,
        BTreeMap::from([
            ("owner".into(), replacement.clone()),
            ("unrelated".into(), unaffected.clone()),
        ]),
        BTreeMap::new(),
    );
    assert_eq!(
        identities(index.prefix("", &visible)),
        identities(clean.prefix("", &visible))
    );
    assert!(
        index
            .query(&LibraryKey::Fqn("A.same".into()), &visible)
            .is_empty()
    );
    assert!(index.replace(4, "owner".into(), None, BTreeSet::new()));
    assert!(index.prefix("", &visible).is_empty());
    assert!(index.reset(5));
    assert!(Arc::ptr_eq(
        index.segment("owner").expect("baseline"),
        &baseline
    ));
    assert!(!index.replace(
        4,
        "owner".into(),
        Some(replacement.clone()),
        BTreeSet::new()
    ));
    assert!(!index.reset(5));
    assert!(index.replace(5, "missing".into(), Some(replacement), BTreeSet::new()));
    assert!(index.segment("consumer").is_none());
    assert!(index.segment("transitive").is_none());
    assert!(Arc::ptr_eq(
        index.segment("unrelated").expect("shared"),
        &unaffected
    ));
    // Replacing the consumer's dependency set removes the old negative search.
    assert!(index.replace(5, "consumer".into(), Some(baseline), BTreeSet::new()));
    assert!(index.replace(5, "missing".into(), None, BTreeSet::new()));
    assert!(index.segment("consumer").is_some());
}
