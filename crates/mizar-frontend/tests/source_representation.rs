//! Inspect the same captured bytes before and after frontend source loading.

use mizar_frontend::source::{
    FrontendSourceLoader, SourceUnit, SourceUnitLoader, SourceUnitRequest, register_source_unit,
};
use mizar_frontend::span_bridge::{LexerByteSpan, SpanBridge};
use mizar_session::MappedSourceRangeKind::{Degraded, Exact};
use mizar_session::{
    BuildSnapshotId, DiskSourceLoader, Edition, InMemorySessionIdAllocator, LoadingMapSegment,
    ModulePath, PackageId, SourceInput, SourceOrigin, SourceOriginInput, TextRange, normalize_path,
};
use std::path::Path;
use std::sync::Arc;

#[test]
fn stored_and_loaded_mirror() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/source-representation");
    let path = root.join("src/mirror.miz").canonicalize().unwrap();
    let stored: Arc<str> = std::fs::read_to_string(&path).unwrap().into();
    let disk = SourceInput {
        package_id: PackageId::new("example"),
        module_path: ModulePath::new("mirror"),
        normalized_path: normalize_path(&root, &path).unwrap(),
        edition: Edition::new("2026"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let loader = FrontendSourceLoader::new(DiskSourceLoader::new(&root));
    let ids = InMemorySessionIdAllocator::new();
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "05".repeat(32)
    ))
    .unwrap();
    let load = |input| {
        loader
            .load_source_unit(SourceUnitRequest { snapshot, input }, &ids)
            .unwrap()
    };
    let buffer = |text| SourceInput {
        origin: SourceOriginInput::OpenBuffer {
            uri: format!("file://{}", path.display()),
            expected_version: 7,
            actual_version: 7,
            text,
        },
        ..disk.clone()
    };
    let capture = buffer(stored.clone());
    let file = load(disk.clone());
    let open = load(capture.clone());
    let disk_bytes = file.canonical_disk_bytes().unwrap();
    let buffer_bytes = open.canonical_open_buffer_bytes(&capture).unwrap();
    let restored =
        SourceUnit::from_canonical_disk_bytes(&disk_bytes, file.source_id, &disk).unwrap();
    let rebound =
        SourceUnit::from_canonical_open_buffer_bytes(&buffer_bytes, open.source_id, &capture)
            .unwrap();
    assert_eq!(restored, file);
    assert_eq!(rebound, open);
    assert_eq!(open.origin, SourceOrigin::OpenBuffer { version: 7 });
    assert_eq!(file.source_text, open.source_text);
    assert_eq!(&stored[..3], "\u{feff}");
    assert_eq!(stored.len(), 102);
    assert_eq!(file.source_text.len(), 97);
    println!(
        "stored ({} bytes) {stored:?}\nloaded ({} bytes) {:?}",
        stored.len(),
        file.source_text.len(),
        file.source_text
    );

    let mut bridge = SpanBridge::new();
    for unit in [&restored, &rebound] {
        register_source_unit(&mut bridge, unit).unwrap();
        let id = unit.source_id;
        let map = unit
            .loading_map
            .as_ref()
            .expect("BOM and CRLF require a loading map");
        assert_eq!(unit.line_map.line_starts(), &[0, 6, 53, 59, 78, 92, 97]);
        assert_eq!(
            map.segments.first(),
            Some(&LoadingMapSegment::RemovedLeadingBom {
                original: TextRange { start: 0, end: 3 }
            })
        );
        assert_eq!(map.original_offset_for_loaded(id, 0), Ok(3));
        assert_eq!(
            map.original_offset_for_loaded(id, unit.source_text.len()),
            Ok(stored.len())
        );
        println!("{:?}    loaded -> original (UTF-8 bytes)", unit.origin);
        for (loaded, expected, kind, expected_text, expected_raw) in [
            (3..5, 6..8, Exact, "π", "π"),
            (5..6, 8..10, Degraded, "\n", "\r\n"),
            (6..13, 10..17, Exact, "theorem", "theorem"),
            (52..53, 56..57, Exact, "\n", "\n"),
            (58..59, 62..64, Degraded, "\n", "\r\n"),
            (61..64, 66..69, Exact, "let", "let"),
        ] {
            let span = LexerByteSpan {
                start: loaded.start,
                end: loaded.end,
            };
            let mapping = bridge.loaded_mapping(id, span).unwrap();
            let raw = mapping.original_input.expect("original range unavailable");
            let range = raw.start..raw.end;
            assert_eq!(range, expected);
            assert_eq!(mapping.kind, kind);
            let text = &unit.source_text[loaded.clone()];
            let original = &stored[range.clone()];
            assert_eq!((text, original), (expected_text, expected_raw));
            println!("{loaded:?} {text:?} -> {range:?} {original:?} {kind:?}");
        }
    }

    // Same URI, version and loaded hash, different original bytes.
    let plain = buffer(open.source_text.clone());
    let unchanged = load(plain.clone());
    assert_eq!(unchanged.source_hash, open.source_hash);
    assert!(
        SourceUnit::from_canonical_open_buffer_bytes(&buffer_bytes, open.source_id, &plain)
            .is_none()
    );
    assert!(unchanged.loading_map.is_none());
    register_source_unit(&mut bridge, &unchanged).unwrap();
    let span = LexerByteSpan { start: 6, end: 13 };
    let mapping = bridge.loaded_mapping(unchanged.source_id, span).unwrap();
    assert_eq!(mapping.original_input, None);
    println!("LF only, no BOM    original mapping unavailable");
}
