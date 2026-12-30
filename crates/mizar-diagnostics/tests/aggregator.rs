use std::{fs, str::FromStr};

use mizar_diagnostics::{
    aggregator::{BuildDiagnosticIndex, DiagnosticAggregationInput},
    explain::{
        ExplanationHandle, ExplanationHandleId, ExplanationHandleInput, ExplanationKind,
        ExplanationPreview, ExplanationPreviewFormat, ExplanationSourceRef, ExplanationSubject,
    },
    failure_record::{
        DiagnosticDetailValue, DiagnosticDetails, DiagnosticDraft, DiagnosticDraftInput,
        DiagnosticFreshness, DiagnosticPrimaryLocation, DiagnosticSpan, DiagnosticSpanRole,
        FailureCategory, PipelinePhase, SpanFreshness,
    },
    fix::{
        FixApplicability, FixCommandRef, FixEdit, FixSafety, FixSuggestion, FixSuggestionId,
        FixSuggestionInput,
    },
    registry::DiagnosticCode,
    sink::{DiagnosticBatch, DiagnosticProducerScope, DiagnosticSink},
};
use mizar_session::{
    BuildSnapshotId, GeneratedSpanAnchor, GeneratedSpanOrigin, Hash, InMemorySessionIdAllocator,
    NormalizedPath, PackageId, SessionIdAllocator, SourceAnchor, SourceId, SourceRange,
    normalize_source_path,
};

#[test]
fn aggregation_is_independent_of_batch_and_production_order() {
    let snapshot = snapshot_id(1);
    let (source_a, source_b) = source_pair(snapshot);
    let parser = draft(
        DraftFixture::new(snapshot, source_b, PipelinePhase::Parser, 8, 9, "parser")
            .detail("agg.case", DiagnosticDetailValue::Integer(2)),
    );
    let resolver = draft(
        DraftFixture::new(
            snapshot,
            source_a,
            PipelinePhase::Resolver,
            2,
            3,
            "resolver",
        )
        .code("E0201")
        .category(FailureCategory::ResolveError)
        .stable_detail_key("resolve.ambiguous_symbol")
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let parser_batch = batch(
        snapshot,
        PipelinePhase::Parser,
        "parser.recovery",
        vec![parser.clone()],
    );
    let resolver_batch = batch(
        snapshot,
        PipelinePhase::Resolver,
        "resolver.names",
        vec![resolver.clone()],
    );

    let forward = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![parser_batch.clone(), resolver_batch.clone()],
    )
    .expect("forward aggregation succeeds");
    let reversed = BuildDiagnosticIndex::from_batches(snapshot, vec![resolver_batch, parser_batch])
        .expect("reversed aggregation succeeds");

    assert_eq!(forward.debug_snapshot(), reversed.debug_snapshot());
    assert_eq!(forward.records()[0].message(), "resolver");
    assert_eq!(forward.records()[0].handle().id.get(), 0);
    assert_eq!(forward.records()[1].message(), "parser");
    assert_eq!(forward.records()[1].handle().id.get(), 1);
    assert_eq!(
        forward.handles_for_source(source_a),
        Some(&[forward.records()[0].handle()][..])
    );
    assert_eq!(
        forward.record_by_id(forward.records()[1].handle().id),
        Some(&forward.records()[1])
    );

    let parser_left = draft(
        DraftFixture::new(
            snapshot,
            source_a,
            PipelinePhase::Parser,
            2,
            3,
            "parser-left",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let parser_right = draft(
        DraftFixture::new(
            snapshot,
            source_b,
            PipelinePhase::Parser,
            8,
            9,
            "parser-right",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(2)),
    );
    let multi_forward = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![parser_right.clone(), parser_left.clone()],
        )],
    )
    .expect("multi-draft forward aggregation succeeds");
    let multi_reversed = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![parser_left, parser_right],
        )],
    )
    .expect("multi-draft reversed aggregation succeeds");
    assert_eq!(
        multi_forward.debug_snapshot(),
        multi_reversed.debug_snapshot()
    );
}

#[test]
fn source_load_locations_have_stable_keys_identity_order_and_stale_filtering() {
    let snapshot = snapshot_id(30);
    let first = source_load_draft(
        snapshot,
        "alpha",
        "src/a.miz",
        "E0602",
        "source.unreadable_file",
        "unreadable source",
    );
    let first_variant = source_load_draft(
        snapshot,
        "alpha",
        "src/a.miz",
        "E0602",
        "source.unreadable_file",
        "zeta wording",
    );
    let second = source_load_draft(
        snapshot,
        "alpha",
        "src/a.miz",
        "E0600",
        "source.unmapped_buffer",
        "generic source-loading failure",
    );
    let other_reason = source_load_draft(
        snapshot,
        "alpha",
        "src/a.miz",
        "E0600",
        "source.unsupported_extension",
        "unsupported source extension",
    );
    let third = source_load_draft(
        snapshot,
        "beta",
        "src/a.miz",
        "E0602",
        "source.unreadable_file",
        "foreign unreadable source",
    );
    let fourth = source_load_draft(
        snapshot,
        "alpha",
        "src/b.miz",
        "E0602",
        "source.unreadable_file",
        "another unreadable source",
    );
    let first_batch = batch(
        snapshot,
        PipelinePhase::SourceLoad,
        "source-loader-a",
        vec![
            third.clone(),
            first_variant.clone(),
            fourth.clone(),
            first.clone(),
        ],
    );
    let first_batch_reversed = batch(
        snapshot,
        PipelinePhase::SourceLoad,
        "source-loader-a",
        vec![first, fourth, first_variant, third],
    );
    let second_batch = batch(
        snapshot,
        PipelinePhase::SourceLoad,
        "source-loader-b",
        vec![second.clone(), other_reason.clone()],
    );
    let second_batch_reversed = batch(
        snapshot,
        PipelinePhase::SourceLoad,
        "source-loader-b",
        vec![other_reason, second],
    );
    let forward = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![first_batch.clone(), second_batch.clone()],
    )
    .expect("source-load aggregation succeeds");
    let reversed = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![second_batch_reversed, first_batch_reversed],
    )
    .expect("reversed source-load aggregation succeeds");

    assert_eq!(forward.debug_snapshot(), reversed.debug_snapshot());
    assert_eq!(forward.len(), 5);
    let keys = forward
        .by_source()
        .keys()
        .map(|key| key.as_str())
        .collect::<Vec<_>>();
    assert!(keys.contains(&"source-load:\"alpha\":\"src/a.miz\""));
    assert!(keys.contains(&"source-load:\"alpha\":\"src/b.miz\""));
    assert!(keys.contains(&"source-load:\"beta\":\"src/a.miz\""));
    assert_eq!(
        forward.records()[0].message(),
        "generic source-loading failure"
    );
    assert_eq!(
        forward.records()[1].stable_detail_key(),
        "source.unsupported_extension"
    );
    assert_eq!(forward.records()[2].message(), "unreadable source");

    let stale_snapshot = snapshot_id(31);
    let stale = source_load_draft(
        stale_snapshot,
        "alpha",
        "src/stale.miz",
        "E0603",
        "source.outside_package_root",
        "outside package root",
    );
    let stale_batch = batch(
        stale_snapshot,
        PipelinePhase::SourceLoad,
        "source-loader-stale",
        vec![stale],
    );
    let current = BuildDiagnosticIndex::from_batches(snapshot, vec![stale_batch])
        .expect("stale source-load batch is accounted for");
    assert!(current.records().is_empty());
    assert_eq!(current.obsolete_drafts().len(), 1);
}

#[test]
fn documentation_aggregation_preserves_identity_numeric_order_and_freshness() {
    let snapshot = snapshot_id(40);
    let location = DiagnosticPrimaryLocation::Documentation {
        publication_hash: Hash::from_bytes([0xab; Hash::BYTE_LEN]),
        package_id: "pkg".into(),
        package_version: None,
        lockfile_identity: None,
        module_path: "src/doc.miz".into(),
        language_edition: "2026".into(),
        block_ordinal: 2,
    };
    let make_input = |primary_location, message: String| DiagnosticDraftInput {
        source_snapshot: snapshot,
        code: DiagnosticCode::from_str("W0405").unwrap(),
        phase: PipelinePhase::Documentation,
        category: FailureCategory::DocumentationWarning,
        stable_detail_key: "documentation.tag.missing_slot".into(),
        message,
        primary_location,
        secondary_spans: vec![],
        notes: vec![],
        details: DiagnosticDetails::new(),
        fixes: vec![],
        explanation: None,
    };
    let scope = DiagnosticPrimaryLocation::DocumentationScope {
        publication_hash: Hash::from_bytes([0xab; Hash::BYTE_LEN]),
        package_id: "pkg".into(),
        package_version: None,
        lockfile_identity: None,
        module_path: "src/doc.miz".into(),
        language_edition: "2026".into(),
    };
    let mut drafts = vec![DiagnosticDraft::new(make_input(scope.clone(), "scope".into())).unwrap()];
    for ordinal in [0, 2, 12, u64::MAX] {
        let mut primary = location.clone();
        if let DiagnosticPrimaryLocation::Documentation { block_ordinal, .. } = &mut primary {
            *block_ordinal = ordinal;
        }
        drafts.push(DiagnosticDraft::new(make_input(primary, format!("block{ordinal}"))).unwrap());
    }
    for field in 0..12 {
        let mut primary = if field < 6 {
            location.clone()
        } else {
            scope.clone()
        };
        if let DiagnosticPrimaryLocation::Documentation {
            publication_hash,
            package_id,
            package_version,
            lockfile_identity,
            module_path,
            language_edition,
            ..
        }
        | DiagnosticPrimaryLocation::DocumentationScope {
            publication_hash,
            package_id,
            package_version,
            lockfile_identity,
            module_path,
            language_edition,
        } = &mut primary
        {
            match field % 6 {
                0 => *publication_hash = Hash::from_bytes([0xcd; Hash::BYTE_LEN]),
                1 => *package_id = "other".into(),
                2 => *package_version = Some(String::new()),
                3 => *lockfile_identity = Some(String::new()),
                4 => *module_path = "other.miz".into(),
                _ => *language_edition = "other".into(),
            }
        }
        drafts.push(DiagnosticDraft::new(make_input(primary, format!("field{field}"))).unwrap());
    }
    drafts.push(DiagnosticDraft::new(make_input(location.clone(), "zeta wording".into())).unwrap());
    for difference in 0..3 {
        let mut input = make_input(location.clone(), format!("difference{difference}"));
        match difference {
            0 => input.code = DiagnosticCode::from_str("W0406").unwrap(),
            1 => input.stable_detail_key = "documentation.other_reason".into(),
            _ => {
                input.details = DiagnosticDetails::from_entries([(
                    "documentation.reason",
                    DiagnosticDetailValue::Integer(1),
                )])
                .unwrap()
            }
        }
        drafts.push(DiagnosticDraft::new(input).unwrap());
    }
    let split = drafts.len() / 2;
    let a = batch(
        snapshot,
        PipelinePhase::Documentation,
        "documentation-a",
        drafts[..split].to_vec(),
    );
    let b = batch(
        snapshot,
        PipelinePhase::Documentation,
        "documentation-b",
        drafts[split..].to_vec(),
    );
    let forward = BuildDiagnosticIndex::from_batches(snapshot, vec![a, b]).unwrap();
    drafts.reverse();
    let reversed = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![
            batch(
                snapshot,
                PipelinePhase::Documentation,
                "documentation-b",
                drafts[..drafts.len() - split].to_vec(),
            ),
            batch(
                snapshot,
                PipelinePhase::Documentation,
                "documentation-a",
                drafts[drafts.len() - split..].to_vec(),
            ),
        ],
    )
    .unwrap();
    assert_eq!(forward.debug_snapshot(), reversed.debug_snapshot());
    assert_eq!(forward.len(), 20);
    assert_eq!(forward.by_source().len(), 7);
    let key = format!(
        "documentation:{}:\"pkg\":None:None:\"src/doc.miz\":\"2026\"",
        "ab".repeat(32)
    );
    assert!(
        forward
            .by_source()
            .keys()
            .any(|actual| actual.as_str() == key)
    );
    let positions = [0, 2, 12, u64::MAX].map(|ordinal| {
        forward
            .records()
            .iter()
            .position(|record| record.message() == format!("block{ordinal}"))
            .unwrap()
    });
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    let scope_position = forward
        .records()
        .iter()
        .position(|record| record.message() == "scope")
        .unwrap();
    assert!(scope_position < positions[0]);
    let stale_snapshot = snapshot_id(41);
    let mut stale_input = make_input(location.clone(), "stale".into());
    stale_input.source_snapshot = stale_snapshot;
    let stale_batch = batch(
        stale_snapshot,
        PipelinePhase::Documentation,
        "documentation-stale",
        vec![DiagnosticDraft::new(stale_input.clone()).unwrap(), {
            stale_input.primary_location = scope;
            DiagnosticDraft::new(stale_input).unwrap()
        }],
    );
    let current = BuildDiagnosticIndex::from_batches(snapshot, vec![stale_batch]).unwrap();
    assert!(current.records().is_empty());
    assert_eq!(current.obsolete_drafts().len(), 2);

    // Supply Markdown/tag conventions at the shared-record seam, without a parser.
    use DiagnosticDetailValue::{List, String as Text};
    let strings = |values: &[&str]| List(values.iter().map(|s| Text((*s).into())).collect());
    let reason = "documentation.tag.missing_slot";
    let occurrence = List(vec![
        Text("ab".repeat(32)),
        List(vec![
            Text("pkg".into()),
            List(vec![]),
            List(vec![]),
            Text("src/doc.miz".into()),
            Text("2026".into()),
        ]),
        strings(&["item", "origin-1", "pkg.T"]),
        Text("2".into()),
        Text(reason.into()),
        strings(&["1", "7"]),
    ]);
    let raw = List(vec![Text("@param".into()), Text(" ".into()), List(vec![])]);
    let occurrence_input = |location, occurrence, message: &str| {
        let mut input = make_input(location, message.into());
        input.details = DiagnosticDetails::from_entries([
            ("documentation.occurrence", occurrence),
            ("documentation.raw", raw.clone()),
            ("documentation.subreason", Text("name".into())),
        ])
        .unwrap();
        input
    };
    let publish = |drafts| {
        BuildDiagnosticIndex::from_batches(
            snapshot,
            vec![batch(
                snapshot,
                PipelinePhase::Documentation,
                "doc8",
                drafts,
            )],
        )
        .unwrap()
    };
    let span = DiagnosticPrimaryLocation::Span(
        DiagnosticSpan::primary(
            SourceRange {
                source_id: source_id(snapshot),
                start: 0,
                end: 1,
            },
            None,
        )
        .unwrap(),
    );
    for primary in [location.clone(), span] {
        let mut drafts = vec![];
        for field in 0..7 {
            let List(mut fields) = occurrence.clone() else {
                unreachable!()
            };
            match field {
                0 => {}
                1 => fields[2] = strings(&["item", "origin-2", "pkg.T"]),
                2 => fields[3] = Text(u64::MAX.to_string()),
                3 => fields[4] = Text("documentation.tag.missing_body".into()),
                4 => fields[5] = strings(&["2", "7"]),
                5 => fields[5] = strings(&["1", "8"]),
                _ => fields[2] = strings(&["item", "origin-1", "pkg.Other"]),
            }
            let mut input = occurrence_input(primary.clone(), List(fields), "alpha");
            if field == 2
                && let DiagnosticPrimaryLocation::Documentation { block_ordinal, .. } =
                    &mut input.primary_location
            {
                *block_ordinal = u64::MAX;
            }
            if field == 3 {
                input.code = DiagnosticCode::from_str("W0406").unwrap();
                input.stable_detail_key = "documentation.tag.missing_body".into();
                input
                    .details
                    .insert("documentation.subreason", Text("returns".into()))
                    .unwrap();
                input
                    .details
                    .insert(
                        "documentation.raw",
                        List(vec![
                            Text("@returns".into()),
                            Text(" ".into()),
                            List(vec![]),
                        ]),
                    )
                    .unwrap();
            }
            drafts.push(DiagnosticDraft::new(input).unwrap());
        }
        drafts.push(
            DiagnosticDraft::new(occurrence_input(primary, occurrence.clone(), "zeta")).unwrap(),
        );
        let forward = publish(drafts.clone());
        drafts.reverse();
        let reversed = publish(drafts);
        assert_eq!(
            forward.len(),
            7,
            "coincident locations retain full occurrence identity"
        );
        assert_eq!(forward.debug_snapshot(), reversed.debug_snapshot());
        assert!(forward.records().iter().all(|r| r.message() == "alpha"));
    }
    let condition = List(vec![occurrence.clone(), raw.clone(), Text("name".into())]);
    let List(mut later) = occurrence.clone() else {
        unreachable!()
    };
    later[4] = Text("documentation.markdown.unmatched_math_delimiter".into());
    later[5] = strings(&["12", "13"]);
    let retained = List(vec![
        condition.clone(),
        condition,
        List(vec![List(later), List(vec![]), Text("inline".into())]),
    ]);
    let mut failed = occurrence_input(location.clone(), occurrence.clone(), "raw fallback");
    failed.code = DiagnosticCode::from_str("W0411").unwrap();
    failed.stable_detail_key = "documentation.markdown.conversion_failure".into();
    let List(mut conversion) = occurrence.clone() else {
        unreachable!()
    };
    conversion[4] = Text(failed.stable_detail_key.clone());
    conversion[5] = List(vec![]);
    failed.details = DiagnosticDetails::from_entries([
        ("documentation.occurrence", List(conversion)),
        ("documentation.raw", List(vec![])),
        ("documentation.subreason", Text("mapping_failed".into())),
        ("documentation.conversion_stage", Text("source_map".into())),
        ("documentation.retained_conditions", retained.clone()),
    ])
    .unwrap();
    let expected = failed.details.clone();
    let mut other_location = location;
    if let DiagnosticPrimaryLocation::Documentation { block_ordinal, .. } = &mut other_location {
        *block_ordinal = 3;
    }
    let List(mut other_occurrence) = occurrence else {
        unreachable!()
    };
    other_occurrence[3] = Text("3".into());
    let other = occurrence_input(other_location, List(other_occurrence), "unaffected block");
    let index = publish(vec![
        DiagnosticDraft::new(failed).unwrap(),
        DiagnosticDraft::new(other).unwrap(),
    ]);
    assert_eq!(index.len(), 2);
    let failure = index
        .records()
        .iter()
        .find(|r| r.code().to_string() == "W0411")
        .unwrap();
    assert_eq!(failure.details(), &expected);
    assert_eq!(
        index
            .records()
            .iter()
            .filter(|r| r.code().to_string() == "W0405")
            .count(),
        1
    );
    assert!(
        index
            .records()
            .iter()
            .any(|r| r.message() == "unaffected block")
    );
}

#[test]
fn deduplication_ignores_message_text_and_uses_deterministic_representative() {
    let snapshot = snapshot_id(2);
    let source_id = source_id(snapshot);
    let later_message = draft(
        DraftFixture::new(
            snapshot,
            source_id,
            PipelinePhase::Parser,
            0,
            1,
            "zeta wording",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let earlier_message = draft(
        DraftFixture::new(
            snapshot,
            source_id,
            PipelinePhase::Parser,
            0,
            1,
            "alpha wording",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );

    let index = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![later_message, earlier_message],
        )],
    )
    .expect("aggregation succeeds");

    assert_eq!(index.len(), 1);
    assert_eq!(
        index.records()[0].code(),
        DiagnosticCode::from_str("E0001").unwrap()
    );
    assert_eq!(
        index.records()[0].stable_detail_key(),
        "syntax.unexpected_token"
    );
    assert_eq!(index.records()[0].message(), "alpha wording");
}

#[test]
fn duplicate_representative_choice_is_independent_of_duplicate_order() {
    let snapshot = snapshot_id(8);
    let source_id = source_id(snapshot);
    let alpha = draft(
        DraftFixture::new(
            snapshot,
            source_id,
            PipelinePhase::Parser,
            0,
            1,
            "alpha wording",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let zeta = draft(
        DraftFixture::new(
            snapshot,
            source_id,
            PipelinePhase::Parser,
            0,
            1,
            "zeta wording",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );

    let forward = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![zeta.clone(), alpha.clone()],
        )],
    )
    .expect("forward duplicate aggregation succeeds");
    let reversed = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![alpha, zeta],
        )],
    )
    .expect("reversed duplicate aggregation succeeds");

    assert_eq!(forward.debug_snapshot(), reversed.debug_snapshot());
    assert_eq!(forward.len(), 1);
    assert_eq!(forward.records()[0].message(), "alpha wording");
}

#[test]
fn duplicate_anchor_shapes_select_the_same_representative_in_both_orders() {
    let snapshot = snapshot_id(31);
    let source_id = source_id(snapshot);
    let zero_range = SourceRange {
        source_id,
        start: 3,
        end: 3,
    };
    let make_draft = |anchor| {
        DiagnosticDraft::new(DiagnosticDraftInput {
            source_snapshot: snapshot,
            code: DiagnosticCode::from_str("E0001").unwrap(),
            phase: PipelinePhase::Parser,
            category: FailureCategory::ParseError,
            stable_detail_key: "syntax.unexpected_token".to_owned(),
            message: "same message".to_owned(),
            primary_location: DiagnosticPrimaryLocation::Span(
                DiagnosticSpan::from_anchor(
                    anchor,
                    DiagnosticSpanRole::Primary,
                    None,
                    SpanFreshness::Current,
                    None,
                )
                .unwrap(),
            ),
            secondary_spans: vec![],
            notes: vec![],
            details: DiagnosticDetails::new(),
            fixes: vec![],
            explanation: None,
        })
        .unwrap()
    };
    let drafts = vec![
        make_draft(SourceAnchor::Point {
            source_id,
            offset: 3,
        }),
        make_draft(SourceAnchor::Generated(
            GeneratedSpanOrigin::new(GeneratedSpanAnchor::Range(zero_range), "generated").unwrap(),
        )),
        make_draft(SourceAnchor::Range(zero_range)),
    ];
    let forward = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            drafts.clone(),
        )],
    )
    .unwrap();
    let reversed = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            drafts.into_iter().rev().collect(),
        )],
    )
    .unwrap();

    assert_eq!(forward.len(), 1);
    assert_eq!(reversed.len(), 1);
    assert_eq!(forward.debug_snapshot(), reversed.debug_snapshot());
    assert_eq!(
        forward.records()[0].debug_snapshot(),
        reversed.records()[0].debug_snapshot()
    );
    let DiagnosticPrimaryLocation::Span(span) = forward.records()[0].primary_location() else {
        panic!("expected span primary location");
    };
    assert_eq!(span.anchor(), &SourceAnchor::Range(zero_range));
}

#[test]
fn deduplication_keeps_diagnostic_code_identity_differences() {
    let snapshot = snapshot_id(9);
    let source_id = source_id(snapshot);
    let first = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let second = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .code("E0002")
            .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );

    let index = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![second, first],
        )],
    )
    .expect("aggregation succeeds");

    assert_eq!(index.len(), 2);
    assert_eq!(
        index
            .records()
            .iter()
            .map(|record| record.code())
            .collect::<Vec<_>>(),
        vec![
            DiagnosticCode::from_str("E0001").unwrap(),
            DiagnosticCode::from_str("E0002").unwrap(),
        ]
    );
}

#[test]
fn deduplication_keeps_each_core_identity_field_difference() {
    let snapshot = snapshot_id(16);
    let (source_id, other_source_id) = source_pair(snapshot);
    let detail = ("agg.case", DiagnosticDetailValue::Integer(1));

    assert_non_deduplicated(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![
                draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                        .detail(detail.0, detail.1.clone()),
                ),
                draft(
                    DraftFixture::new(
                        snapshot,
                        other_source_id,
                        PipelinePhase::Parser,
                        0,
                        1,
                        "same",
                    )
                    .detail(detail.0, detail.1.clone()),
                ),
            ],
        )],
    );

    assert_non_deduplicated(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![
                draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                        .detail(detail.0, detail.1.clone()),
                ),
                draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 2, 3, "same")
                        .detail(detail.0, detail.1.clone()),
                ),
            ],
        )],
    );

    assert_non_deduplicated(
        snapshot,
        vec![
            batch(
                snapshot,
                PipelinePhase::Parser,
                "parser.recovery",
                vec![draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                        .detail(detail.0, detail.1.clone()),
                )],
            ),
            batch(
                snapshot,
                PipelinePhase::Resolver,
                "resolver.names",
                vec![draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Resolver, 0, 1, "same")
                        .detail(detail.0, detail.1.clone()),
                )],
            ),
        ],
    );

    assert_non_deduplicated(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![
                draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                        .detail(detail.0, detail.1.clone()),
                ),
                draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                        .category(FailureCategory::ResolveError)
                        .detail(detail.0, detail.1.clone()),
                ),
            ],
        )],
    );

    assert_non_deduplicated(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![
                draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                        .detail(detail.0, detail.1.clone()),
                ),
                draft(
                    DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                        .stable_detail_key("syntax.alternate")
                        .detail(detail.0, detail.1),
                ),
            ],
        )],
    );
}

#[test]
fn deduplication_keeps_structured_identity_differences() {
    let snapshot = snapshot_id(3);
    let source_id = source_id(snapshot);
    let base = DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
        .detail("agg.case", DiagnosticDetailValue::Integer(1));
    let detail_variant =
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(2));
    let fix_variant = DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
        .detail("agg.case", DiagnosticDetailValue::Integer(1))
        .fix("agg.insert_token");
    let explanation_variant =
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .explanation("agg.explain_token");

    let index = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![
                draft(explanation_variant),
                draft(fix_variant),
                draft(detail_variant),
                draft(base),
            ],
        )],
    )
    .expect("aggregation succeeds");

    assert_eq!(index.len(), 4);
    assert_eq!(
        index
            .records()
            .iter()
            .map(|record| record.handle().id.get())
            .collect::<Vec<_>>(),
        vec![0, 1, 2, 3]
    );
    assert!(
        index
            .records()
            .iter()
            .any(|record| !record.fixes().is_empty())
    );
    assert!(
        index
            .records()
            .iter()
            .any(|record| record.explanation().is_some())
    );
}

#[test]
fn deduplication_keeps_distinct_fix_and_explanation_identities() {
    let snapshot = snapshot_id(10);
    let source_id = source_id(snapshot);
    let fix_a = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .fix("agg.fix_a"),
    );
    let fix_b = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .fix("agg.fix_b"),
    );
    let exp_a = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 2, 3, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .explanation("agg.exp_a"),
    );
    let exp_b = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 2, 3, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .explanation("agg.exp_b"),
    );

    let index = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![fix_b, exp_b, fix_a, exp_a],
        )],
    )
    .expect("aggregation succeeds");

    assert_eq!(index.len(), 4);
    assert_eq!(
        index
            .records()
            .iter()
            .filter(|record| !record.fixes().is_empty())
            .map(|record| record.fixes()[0].id().identity())
            .collect::<Vec<_>>(),
        vec!["agg.fix_a", "agg.fix_b"]
    );
    assert_eq!(
        index
            .records()
            .iter()
            .filter_map(|record| record.explanation())
            .map(|explanation| explanation.id().identity())
            .collect::<Vec<_>>(),
        vec!["agg.exp_a", "agg.exp_b"]
    );
}

#[test]
fn deduplication_uses_structured_fix_payload_but_not_title_text() {
    let snapshot = snapshot_id(17);
    let source_id = source_id(snapshot);
    let alpha_title = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .structured_fix(text_fix(
                source_id,
                "agg.structured_fix",
                "alpha title",
                FixSafety::LocalTextEdit,
                None,
            )),
    );
    let zeta_title = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .structured_fix(text_fix(
                source_id,
                "agg.structured_fix",
                "zeta title",
                FixSafety::LocalTextEdit,
                None,
            )),
    );

    let title_only_index = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![zeta_title, alpha_title],
        )],
    )
    .expect("aggregation succeeds");
    assert_eq!(title_only_index.len(), 1);
    assert_eq!(
        title_only_index.records()[0].fixes()[0].title(),
        "alpha title"
    );

    let local = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .structured_fix(text_fix(
                source_id,
                "agg.structured_fix",
                "same title",
                FixSafety::LocalTextEdit,
                None,
            )),
    );
    let snapshot_bound = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .structured_fix(text_fix(
                source_id,
                "agg.structured_fix",
                "same title",
                FixSafety::SnapshotBound,
                Some(snapshot),
            )),
    );

    let payload_index = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![snapshot_bound, local],
        )],
    )
    .expect("aggregation succeeds");
    assert_eq!(payload_index.len(), 2);
    assert_eq!(
        payload_index
            .records()
            .iter()
            .map(|record| record.fixes()[0].safety())
            .collect::<Vec<_>>(),
        vec![FixSafety::LocalTextEdit, FixSafety::SnapshotBound]
    );
}

#[test]
fn deduplication_includes_each_canonical_fix_payload_field_and_normalizes_fix_order() {
    let snapshot = snapshot_id(18);
    let other_snapshot = snapshot_id(19);
    let (source_id, alternate_fix_source_id) = source_pair(snapshot);
    let cases = [
        (
            "id",
            structured_text_fix(StructuredFixFixture::new(source_id).identity("agg.fix_id_a")),
            structured_text_fix(StructuredFixFixture::new(source_id).identity("agg.fix_id_b")),
        ),
        (
            "producer key",
            structured_text_fix(
                StructuredFixFixture::new(source_id).producer_key(Some("agg.producer_a")),
            ),
            structured_text_fix(
                StructuredFixFixture::new(source_id).producer_key(Some("agg.producer_b")),
            ),
        ),
        (
            "applicability",
            structured_text_fix(
                StructuredFixFixture::new(source_id)
                    .applicability(FixApplicability::MachineApplicable),
            ),
            structured_text_fix(
                StructuredFixFixture::new(source_id)
                    .applicability(FixApplicability::MaybeIncorrect),
            ),
        ),
        (
            "safety",
            structured_text_fix(
                StructuredFixFixture::new(source_id)
                    .safety(FixSafety::LocalTextEdit)
                    .required_snapshot(Some(snapshot)),
            ),
            structured_text_fix(
                StructuredFixFixture::new(source_id)
                    .safety(FixSafety::SnapshotBound)
                    .required_snapshot(Some(snapshot)),
            ),
        ),
        (
            "edit source",
            structured_text_fix(StructuredFixFixture::new(source_id)),
            structured_text_fix(StructuredFixFixture::new(alternate_fix_source_id)),
        ),
        (
            "edit range",
            structured_text_fix(StructuredFixFixture::new(source_id).range(1, 1)),
            structured_text_fix(StructuredFixFixture::new(source_id).range(2, 2)),
        ),
        (
            "replacement",
            structured_text_fix(StructuredFixFixture::new(source_id).replacement(" inserted")),
            structured_text_fix(StructuredFixFixture::new(source_id).replacement(" replacement")),
        ),
        (
            "expected text",
            structured_text_fix(StructuredFixFixture::new(source_id).expected_text(Some(""))),
            structured_text_fix(StructuredFixFixture::new(source_id).expected_text(Some("old"))),
        ),
        (
            "snapshot precondition",
            structured_text_fix(
                StructuredFixFixture::new(source_id)
                    .safety(FixSafety::SnapshotBound)
                    .required_snapshot(Some(snapshot)),
            ),
            structured_text_fix(
                StructuredFixFixture::new(source_id)
                    .safety(FixSafety::SnapshotBound)
                    .required_snapshot(Some(other_snapshot)),
            ),
        ),
        (
            "hash precondition",
            structured_text_fix(
                StructuredFixFixture::new(source_id)
                    .safety(FixSafety::ArtifactAssisted)
                    .required_text_hash(Some(Hash::from_bytes([1; Hash::BYTE_LEN]))),
            ),
            structured_text_fix(
                StructuredFixFixture::new(source_id)
                    .safety(FixSafety::ArtifactAssisted)
                    .required_text_hash(Some(Hash::from_bytes([2; Hash::BYTE_LEN]))),
            ),
        ),
        (
            "command reference",
            command_fix("agg.command_fix", "agg.command_a"),
            command_fix("agg.command_fix", "agg.command_b"),
        ),
    ];

    for (label, left_fix, right_fix) in cases {
        let left = draft(
            DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                .detail("agg.case", DiagnosticDetailValue::Integer(1))
                .structured_fix(left_fix),
        );
        let right = draft(
            DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
                .detail("agg.case", DiagnosticDetailValue::Integer(1))
                .structured_fix(right_fix),
        );
        let index = BuildDiagnosticIndex::from_batches(
            snapshot,
            vec![batch(
                snapshot,
                PipelinePhase::Parser,
                "parser.recovery",
                vec![right, left],
            )],
        )
        .expect("aggregation succeeds");
        assert_eq!(index.len(), 2, "{label}");
    }

    let fix_a = structured_text_fix(StructuredFixFixture::new(source_id).identity("agg.order_a"));
    let fix_b = structured_text_fix(
        StructuredFixFixture::new(source_id)
            .identity("agg.order_b")
            .range(2, 2),
    );
    let forward = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 4, 5, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(2))
            .structured_fix(fix_b.clone())
            .structured_fix(fix_a.clone()),
    );
    let reversed = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 4, 5, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(2))
            .structured_fix(fix_a)
            .structured_fix(fix_b),
    );
    let index = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![forward, reversed],
        )],
    )
    .expect("aggregation succeeds");
    assert_eq!(index.len(), 1);
    assert_eq!(
        index.records()[0]
            .fixes()
            .iter()
            .map(|fix| fix.id().identity())
            .collect::<Vec<_>>(),
        vec!["agg.order_a", "agg.order_b"]
    );
}

#[test]
fn deduplication_includes_canonical_explanation_fields_but_not_preview_text() {
    let snapshot = snapshot_id(20);
    let source_id = source_id(snapshot);
    let same_identity_alpha = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .structured_explanation(structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical").preview("alpha"),
            )),
    );
    let same_identity_zeta = draft(
        DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 0, 1, "same")
            .detail("agg.case", DiagnosticDetailValue::Integer(1))
            .structured_explanation(structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical").preview("zeta"),
            )),
    );

    let preview_index = BuildDiagnosticIndex::from_batches(
        snapshot,
        vec![batch(
            snapshot,
            PipelinePhase::Parser,
            "parser.recovery",
            vec![same_identity_zeta, same_identity_alpha],
        )],
    )
    .expect("aggregation succeeds");
    assert_eq!(preview_index.len(), 1);
    assert_eq!(
        preview_index.records()[0]
            .explanation()
            .and_then(ExplanationHandle::preview)
            .map(ExplanationPreview::text),
        Some("alpha")
    );

    let cases = vec![
        (
            "id",
            structured_explanation(StructuredExplanationFixture::new("agg.explain_id_a")),
            structured_explanation(StructuredExplanationFixture::new("agg.explain_id_b")),
        ),
        (
            "kind",
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .kind(ExplanationKind::DiagnosticContext),
            ),
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .kind(ExplanationKind::ProofFailure),
            ),
        ),
        (
            "subject",
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .subject(ExplanationSubject::Expression("expr.left".to_owned())),
            ),
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .subject(ExplanationSubject::Expression("expr.right".to_owned())),
            ),
        ),
        (
            "source",
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .source(ExplanationSourceRef::PreviewOnly),
            ),
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical").source(
                    ExplanationSourceRef::QueryService {
                        service_key: "agg.explain_service".to_owned(),
                        query_key: "agg.query_key".to_owned(),
                    },
                ),
            ),
        ),
        (
            "snapshot precondition",
            structured_explanation(StructuredExplanationFixture::new("agg.explain_canonical")),
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .required_snapshot(Some(snapshot)),
            ),
        ),
        (
            "artifact hash precondition",
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .required_artifact_hash(Some(Hash::from_bytes([1; Hash::BYTE_LEN]))),
            ),
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .required_artifact_hash(Some(Hash::from_bytes([2; Hash::BYTE_LEN]))),
            ),
        ),
        (
            "summary hash",
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .summary_hash(Some(Hash::from_bytes([3; Hash::BYTE_LEN]))),
            ),
            structured_explanation(
                StructuredExplanationFixture::new("agg.explain_canonical")
                    .summary_hash(Some(Hash::from_bytes([4; Hash::BYTE_LEN]))),
            ),
        ),
    ];

    for (label, left_explanation, right_explanation) in cases {
        let left = draft(
            DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 2, 3, "same")
                .detail("agg.case", DiagnosticDetailValue::Integer(2))
                .structured_explanation(left_explanation),
        );
        let right = draft(
            DraftFixture::new(snapshot, source_id, PipelinePhase::Parser, 2, 3, "same")
                .detail("agg.case", DiagnosticDetailValue::Integer(2))
                .structured_explanation(right_explanation),
        );
        let index = BuildDiagnosticIndex::from_batches(
            snapshot,
            vec![batch(
                snapshot,
                PipelinePhase::Parser,
                "parser.recovery",
                vec![right, left],
            )],
        )
        .expect("aggregation succeeds");
        assert_eq!(index.len(), 2, "{label}");
    }
}

#[test]
fn obsolete_snapshot_drafts_are_withheld_from_current_publication() {
    let current = snapshot_id(4);
    let stale = snapshot_id(5);
    let current_source = source_id(current);
    let stale_source = source_id(stale);
    let current_draft = draft(
        DraftFixture::new(
            current,
            current_source,
            PipelinePhase::Parser,
            0,
            1,
            "current",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(0)),
    );
    let stale_draft = draft(
        DraftFixture::new(stale, stale_source, PipelinePhase::Parser, 0, 1, "stale")
            .detail("agg.case", DiagnosticDetailValue::Integer(0)),
    );

    let index = BuildDiagnosticIndex::from_batches(
        current,
        vec![
            batch(
                stale,
                PipelinePhase::Parser,
                "parser.stale",
                vec![stale_draft],
            ),
            batch(
                current,
                PipelinePhase::Parser,
                "parser.current",
                vec![current_draft],
            ),
        ],
    )
    .expect("aggregation succeeds");

    assert_eq!(index.len(), 1);
    assert_eq!(index.obsolete_drafts().len(), 1);
    assert_eq!(index.obsolete_drafts()[0].source_snapshot(), stale);
    assert_eq!(index.obsolete_drafts()[0].producer_name(), "parser.stale");
    assert!(matches!(
        index.records()[0].freshness(),
        DiagnosticFreshness::Current { source_snapshot } if *source_snapshot == current
    ));
}

#[test]
fn obsolete_accounting_is_independent_of_stale_input_order() {
    let current = snapshot_id(11);
    let stale_a = snapshot_id(12);
    let stale_b = snapshot_id(13);
    let stale_a_source = source_id(stale_a);
    let stale_b_source = source_id(stale_b);
    let stale_a_draft = draft(
        DraftFixture::new(
            stale_a,
            stale_a_source,
            PipelinePhase::Parser,
            4,
            5,
            "stale-a",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(2)),
    );
    let stale_b_draft = draft(
        DraftFixture::new(
            stale_b,
            stale_b_source,
            PipelinePhase::Parser,
            0,
            1,
            "stale-b",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );

    let forward = BuildDiagnosticIndex::from_batches(
        current,
        vec![
            batch(
                stale_b,
                PipelinePhase::Parser,
                "parser.z",
                vec![stale_b_draft.clone()],
            ),
            batch(
                stale_a,
                PipelinePhase::Parser,
                "parser.a",
                vec![stale_a_draft.clone()],
            ),
        ],
    )
    .expect("forward aggregation succeeds");
    let reversed = BuildDiagnosticIndex::from_batches(
        current,
        vec![
            batch(
                stale_a,
                PipelinePhase::Parser,
                "parser.a",
                vec![stale_a_draft],
            ),
            batch(
                stale_b,
                PipelinePhase::Parser,
                "parser.z",
                vec![stale_b_draft],
            ),
        ],
    )
    .expect("reversed aggregation succeeds");

    assert_eq!(forward.records(), &[]);
    assert_eq!(forward.obsolete_drafts().len(), 2);
    assert_eq!(forward.debug_snapshot(), reversed.debug_snapshot());
    assert_eq!(forward.obsolete_drafts()[0].source_snapshot(), stale_a);
    assert_eq!(forward.obsolete_drafts()[1].source_snapshot(), stale_b);
}

#[test]
fn mixed_revisions_keep_all_stale_ties_and_only_the_best_current_presentation() {
    let (first, second, current) = (snapshot_id(71), snapshot_id(72), snapshot_id(73));
    let one = |snapshot, message| {
        let phase = PipelinePhase::Parser;
        let item = draft(DraftFixture::new(
            snapshot,
            source_id(snapshot),
            phase,
            0,
            1,
            message,
        ));
        batch(snapshot, phase, "parser.retry", vec![item])
    };
    let mut batches = vec![
        one(second, "z"),
        one(current, "z"),
        one(first, "b"),
        one(current, "b"),
        one(second, "a"),
        one(current, "m"),
        one(second, "a"),
    ];
    let index = BuildDiagnosticIndex::from_batches(current, batches.clone()).unwrap();
    batches.reverse();
    assert_eq!(
        index,
        BuildDiagnosticIndex::from_batches(current, batches).unwrap()
    );
    assert_eq!(index.len(), 1);
    let record = &index.records()[0];
    assert_eq!(record.message(), "b");
    assert_eq!(record.handle().snapshot, current);
    assert_eq!(record.handle().id.get(), 0);
    assert_eq!(
        record.freshness(),
        &DiagnosticFreshness::Current {
            source_snapshot: current
        }
    );
    assert_eq!(
        index
            .obsolete_drafts()
            .iter()
            .map(|item| (item.source_snapshot(), item.draft().message()))
            .collect::<Vec<_>>(),
        [(first, "b"), (second, "a"), (second, "a"), (second, "z")]
    );
}

#[test]
fn obsolete_accounting_uses_same_snapshot_tie_breakers() {
    let current = snapshot_id(14);
    let stale = snapshot_id(15);
    let stale_source = source_id(stale);
    let producer_z = draft(
        DraftFixture::new(
            stale,
            stale_source,
            PipelinePhase::Parser,
            0,
            1,
            "producer-z",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let producer_a = draft(
        DraftFixture::new(
            stale,
            stale_source,
            PipelinePhase::Parser,
            0,
            1,
            "producer-a",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let local_z = draft(
        DraftFixture::new(stale, stale_source, PipelinePhase::Parser, 0, 1, "z-local")
            .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let local_a = draft(
        DraftFixture::new(stale, stale_source, PipelinePhase::Parser, 0, 1, "a-local")
            .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let tie_z = draft(
        DraftFixture::new(stale, stale_source, PipelinePhase::Parser, 0, 1, "z-tie")
            .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );
    let tie_a = draft(
        DraftFixture::new(stale, stale_source, PipelinePhase::Parser, 0, 1, "a-tie")
            .detail("agg.case", DiagnosticDetailValue::Integer(1)),
    );

    let index = BuildDiagnosticIndex::from_batches(
        current,
        vec![
            batch(stale, PipelinePhase::Parser, "parser.z", vec![producer_z]),
            batch(stale, PipelinePhase::Parser, "parser.tie", vec![tie_z]),
            batch(
                stale,
                PipelinePhase::Parser,
                "parser.m",
                vec![local_z, local_a],
            ),
            batch(stale, PipelinePhase::Parser, "parser.tie", vec![tie_a]),
            batch(stale, PipelinePhase::Parser, "parser.a", vec![producer_a]),
        ],
    )
    .expect("aggregation succeeds");

    assert_eq!(
        index
            .obsolete_drafts()
            .iter()
            .map(|obsolete| {
                (
                    obsolete.producer_name(),
                    obsolete.local_ordinal(),
                    obsolete.draft().message(),
                )
            })
            .collect::<Vec<_>>(),
        vec![
            ("parser.a", 0, "producer-a"),
            ("parser.m", 0, "z-local"),
            ("parser.m", 1, "a-local"),
            ("parser.tie", 0, "a-tie"),
            ("parser.tie", 0, "z-tie"),
            ("parser.z", 0, "producer-z"),
        ]
    );
}

#[test]
fn index_debug_snapshot_is_byte_stable() {
    let current = snapshot_id(6);
    let stale = snapshot_id(7);
    let current_source = source_id(current);
    let stale_source = source_id(stale);
    let current_draft = draft(
        DraftFixture::new(
            current,
            current_source,
            PipelinePhase::Parser,
            0,
            1,
            "current",
        )
        .detail("agg.case", DiagnosticDetailValue::Integer(0)),
    );
    let stale_draft = draft(
        DraftFixture::new(stale, stale_source, PipelinePhase::Parser, 0, 1, "stale")
            .detail("agg.case", DiagnosticDetailValue::Integer(0)),
    );
    let index = BuildDiagnosticIndex::aggregate(DiagnosticAggregationInput::new(
        current,
        vec![
            batch(
                stale,
                PipelinePhase::Parser,
                "parser.stale",
                vec![stale_draft],
            ),
            batch(
                current,
                PipelinePhase::Parser,
                "parser.current",
                vec![current_draft],
            ),
        ],
    ))
    .expect("aggregation succeeds");

    assert_eq!(
        index.debug_snapshot(),
        concat!(
            "kind=index\n",
            "snapshot=mizar-session-build-snapshot-v1:",
            "0606060606060606060606060606060606060606060606060606060606060606\n",
            "record_count=1\n",
            "obsolete_count=1\n",
            "record[0]=kind=record\\nhandle=mizar-session-build-snapshot-v1:",
            "0606060606060606060606060606060606060606060606060606060606060606#0\\n",
            "code=E0001\\nsemantic_name=\"syntax.unexpected_token\"\\nseverity=error\\n",
            "phase=parser\\ncategory=parse_error\\n",
            "stable_detail_key=\"syntax.unexpected_token\"\\nmessage=\"current\"\\n",
            "source_snapshot=mizar-session-build-snapshot-v1:",
            "0606060606060606060606060606060606060606060606060606060606060606\\n",
            "freshness=current(source_snapshot=mizar-session-build-snapshot-v1:",
            "0606060606060606060606060606060606060606060606060606060606060606)\\n",
            "primary=SourceId(OpaqueId(1)):0..1:primary:current:none:none\\n",
            "secondary=[]\\nnotes=[]\\ndetails={agg.case=int:0}\\nfixes=[]\\n",
            "explanation=none\\nrelated=[]\n",
            "obsolete[0]=source_snapshot=mizar-session-build-snapshot-v1:",
            "0707070707070707070707070707070707070707070707070707070707070707;",
            "producer_name=\"parser.stale\";local_ordinal=0;draft=kind=draft\\n",
            "handle=none\\ncode=E0001\\nsemantic_name=none\\nseverity=none\\n",
            "phase=parser\\ncategory=parse_error\\n",
            "stable_detail_key=\"syntax.unexpected_token\"\\nmessage=\"stale\"\\n",
            "source_snapshot=mizar-session-build-snapshot-v1:",
            "0707070707070707070707070707070707070707070707070707070707070707\\n",
            "freshness=draft\\nprimary=SourceId(OpaqueId(1)):0..1:primary:current:none:none\\n",
            "secondary=[]\\nnotes=[]\\ndetails={agg.case=int:0}\\nfixes=[]\\n",
            "explanation=none\\nrelated=[]\n",
        )
    );
}

#[derive(Clone)]
struct DraftFixture {
    snapshot: BuildSnapshotId,
    source_id: SourceId,
    phase: PipelinePhase,
    start: usize,
    end: usize,
    message: &'static str,
    code: &'static str,
    category: FailureCategory,
    stable_detail_key: &'static str,
    details: Vec<(&'static str, DiagnosticDetailValue)>,
    fixes: Vec<FixSuggestion>,
    explanation: Option<ExplanationHandle>,
}

impl DraftFixture {
    fn new(
        snapshot: BuildSnapshotId,
        source_id: SourceId,
        phase: PipelinePhase,
        start: usize,
        end: usize,
        message: &'static str,
    ) -> Self {
        Self {
            snapshot,
            source_id,
            phase,
            start,
            end,
            message,
            code: "E0001",
            category: FailureCategory::ParseError,
            stable_detail_key: "syntax.unexpected_token",
            details: Vec::new(),
            fixes: Vec::new(),
            explanation: None,
        }
    }

    fn code(mut self, code: &'static str) -> Self {
        self.code = code;
        self
    }

    fn category(mut self, category: FailureCategory) -> Self {
        self.category = category;
        self
    }

    fn stable_detail_key(mut self, stable_detail_key: &'static str) -> Self {
        self.stable_detail_key = stable_detail_key;
        self
    }

    fn detail(mut self, key: &'static str, value: DiagnosticDetailValue) -> Self {
        self.details.push((key, value));
        self
    }

    fn fix(mut self, identity: &'static str) -> Self {
        self.fixes.push(informational_fix(identity, identity));
        self
    }

    fn structured_fix(mut self, fix: FixSuggestion) -> Self {
        self.fixes.push(fix);
        self
    }

    fn explanation(mut self, identity: &'static str) -> Self {
        self.explanation = Some(explanation(identity, identity));
        self
    }

    fn structured_explanation(mut self, explanation: ExplanationHandle) -> Self {
        self.explanation = Some(explanation);
        self
    }
}

fn draft(fixture: DraftFixture) -> DiagnosticDraft {
    DiagnosticDraft::new(DiagnosticDraftInput {
        source_snapshot: fixture.snapshot,
        code: DiagnosticCode::from_str(fixture.code).expect("allocated code"),
        phase: fixture.phase,
        category: fixture.category,
        stable_detail_key: fixture.stable_detail_key.to_owned(),
        message: fixture.message.to_owned(),
        primary_location: DiagnosticPrimaryLocation::Span(
            DiagnosticSpan::primary(
                SourceRange {
                    source_id: fixture.source_id,
                    start: fixture.start,
                    end: fixture.end,
                },
                None,
            )
            .expect("valid primary span"),
        ),
        secondary_spans: vec![],
        notes: vec![],
        details: DiagnosticDetails::from_entries(fixture.details).expect("valid details"),
        fixes: fixture.fixes,
        explanation: fixture.explanation,
    })
    .expect("valid draft")
}

fn source_load_draft(
    snapshot: BuildSnapshotId,
    package: &str,
    path: &str,
    code: &str,
    stable_detail_key: &str,
    message: &str,
) -> DiagnosticDraft {
    DiagnosticDraft::new(DiagnosticDraftInput {
        source_snapshot: snapshot,
        code: DiagnosticCode::from_str(code).expect("allocated source-load code"),
        phase: PipelinePhase::SourceLoad,
        category: FailureCategory::SourceLoadError,
        stable_detail_key: stable_detail_key.to_owned(),
        message: message.to_owned(),
        primary_location: DiagnosticPrimaryLocation::SourceLoad {
            package_id: PackageId::new(package),
            path: normalized_path(path),
        },
        secondary_spans: vec![],
        notes: vec![],
        details: DiagnosticDetails::new(),
        fixes: vec![],
        explanation: None,
    })
    .expect("valid source-load draft")
}

fn normalized_path(path: &str) -> NormalizedPath {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "mizar-diagnostics-source-load-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir(&root).expect("create isolated fixture root");
    let full_path = root.join(path);
    fs::create_dir_all(full_path.parent().expect("source path parent")).expect("create source dir");
    fs::write(&full_path, b"source fixture\n").expect("write source fixture");
    let normalized = normalize_source_path(&root, &full_path).expect("normalize source path");
    fs::remove_dir_all(&root).expect("remove fixture root");
    normalized
}

fn batch(
    snapshot: BuildSnapshotId,
    phase: PipelinePhase,
    producer_name: &'static str,
    drafts: Vec<DiagnosticDraft>,
) -> DiagnosticBatch {
    let mut sink =
        DiagnosticSink::new(DiagnosticProducerScope::new(phase, snapshot, producer_name));
    for draft in drafts {
        sink.emit(draft).expect("fixture draft matches sink scope");
    }
    sink.into_batch()
}

fn assert_non_deduplicated(snapshot: BuildSnapshotId, batches: Vec<DiagnosticBatch>) {
    let index =
        BuildDiagnosticIndex::from_batches(snapshot, batches).expect("aggregation succeeds");
    assert_eq!(index.len(), 2);
}

fn informational_fix(identity: &str, title: &str) -> FixSuggestion {
    FixSuggestion::informational(
        FixSuggestionId::new(identity).expect("valid fix identity"),
        title,
    )
    .expect("valid informational fix")
}

fn text_fix(
    source_id: SourceId,
    identity: &str,
    title: &str,
    safety: FixSafety,
    required_snapshot: Option<BuildSnapshotId>,
) -> FixSuggestion {
    FixSuggestion::new(FixSuggestionInput {
        id: FixSuggestionId::new(identity).expect("valid fix identity"),
        producer_key: Some("agg.producer_fix".to_owned()),
        title: title.to_owned(),
        applicability: FixApplicability::MachineApplicable,
        safety,
        edits: vec![
            FixEdit::new(
                SourceRange {
                    source_id,
                    start: 1,
                    end: 1,
                },
                " inserted",
                Some(String::new()),
            )
            .expect("valid edit"),
        ],
        command: None,
        required_snapshot,
        required_text_hash: None,
    })
    .expect("valid text fix")
}

#[derive(Clone)]
struct StructuredFixFixture {
    source_id: SourceId,
    identity: &'static str,
    producer_key: Option<&'static str>,
    title: &'static str,
    applicability: FixApplicability,
    safety: FixSafety,
    start: usize,
    end: usize,
    replacement: &'static str,
    expected_text: Option<&'static str>,
    required_snapshot: Option<BuildSnapshotId>,
    required_text_hash: Option<Hash>,
}

impl StructuredFixFixture {
    fn new(source_id: SourceId) -> Self {
        Self {
            source_id,
            identity: "agg.structured_fix",
            producer_key: Some("agg.producer_fix"),
            title: "structured fix",
            applicability: FixApplicability::MachineApplicable,
            safety: FixSafety::LocalTextEdit,
            start: 1,
            end: 1,
            replacement: " inserted",
            expected_text: Some(""),
            required_snapshot: None,
            required_text_hash: None,
        }
    }

    fn identity(mut self, identity: &'static str) -> Self {
        self.identity = identity;
        self
    }

    fn producer_key(mut self, producer_key: Option<&'static str>) -> Self {
        self.producer_key = producer_key;
        self
    }

    fn applicability(mut self, applicability: FixApplicability) -> Self {
        self.applicability = applicability;
        self
    }

    fn safety(mut self, safety: FixSafety) -> Self {
        self.safety = safety;
        self
    }

    fn range(mut self, start: usize, end: usize) -> Self {
        self.start = start;
        self.end = end;
        self
    }

    fn replacement(mut self, replacement: &'static str) -> Self {
        self.replacement = replacement;
        self
    }

    fn expected_text(mut self, expected_text: Option<&'static str>) -> Self {
        self.expected_text = expected_text;
        self
    }

    fn required_snapshot(mut self, required_snapshot: Option<BuildSnapshotId>) -> Self {
        self.required_snapshot = required_snapshot;
        self
    }

    fn required_text_hash(mut self, required_text_hash: Option<Hash>) -> Self {
        self.required_text_hash = required_text_hash;
        self
    }
}

fn structured_text_fix(fixture: StructuredFixFixture) -> FixSuggestion {
    FixSuggestion::new(FixSuggestionInput {
        id: FixSuggestionId::new(fixture.identity).expect("valid fix identity"),
        producer_key: fixture.producer_key.map(str::to_owned),
        title: fixture.title.to_owned(),
        applicability: fixture.applicability,
        safety: fixture.safety,
        edits: vec![
            FixEdit::new(
                SourceRange {
                    source_id: fixture.source_id,
                    start: fixture.start,
                    end: fixture.end,
                },
                fixture.replacement,
                fixture.expected_text.map(str::to_owned),
            )
            .expect("valid edit"),
        ],
        command: None,
        required_snapshot: fixture.required_snapshot,
        required_text_hash: fixture.required_text_hash,
    })
    .expect("valid structured text fix")
}

fn command_fix(identity: &str, command: &str) -> FixSuggestion {
    FixSuggestion::new(FixSuggestionInput {
        id: FixSuggestionId::new(identity).expect("valid fix identity"),
        producer_key: Some("agg.command_producer".to_owned()),
        title: "command fix".to_owned(),
        applicability: FixApplicability::MaybeIncorrect,
        safety: FixSafety::CommandOnly,
        edits: Vec::new(),
        command: Some(FixCommandRef::new(command).expect("valid command ref")),
        required_snapshot: None,
        required_text_hash: None,
    })
    .expect("valid command fix")
}

fn explanation(identity: &str, preview: &str) -> ExplanationHandle {
    ExplanationHandle::preview_only(
        ExplanationHandleId::new(identity).expect("valid explanation identity"),
        DiagnosticCode::from_str("E0001").expect("allocated code"),
        "syntax.unexpected_token",
        Some(ExplanationPreview::new(
            ExplanationPreviewFormat::PlainText,
            preview,
        )),
    )
    .expect("valid explanation handle")
}

#[derive(Clone)]
struct StructuredExplanationFixture {
    identity: &'static str,
    kind: ExplanationKind,
    subject: ExplanationSubject,
    source: ExplanationSourceRef,
    required_snapshot: Option<BuildSnapshotId>,
    required_artifact_hash: Option<Hash>,
    summary_hash: Option<Hash>,
    preview: &'static str,
}

impl StructuredExplanationFixture {
    fn new(identity: &'static str) -> Self {
        Self {
            identity,
            kind: ExplanationKind::DiagnosticContext,
            subject: ExplanationSubject::Diagnostic {
                code: DiagnosticCode::from_str("E0001").expect("allocated code"),
                stable_detail_key: "syntax.unexpected_token".to_owned(),
            },
            source: ExplanationSourceRef::PreviewOnly,
            required_snapshot: None,
            required_artifact_hash: None,
            summary_hash: None,
            preview: "preview",
        }
    }

    fn kind(mut self, kind: ExplanationKind) -> Self {
        self.kind = kind;
        self
    }

    fn subject(mut self, subject: ExplanationSubject) -> Self {
        self.subject = subject;
        self
    }

    fn source(mut self, source: ExplanationSourceRef) -> Self {
        self.source = source;
        self
    }

    fn required_snapshot(mut self, required_snapshot: Option<BuildSnapshotId>) -> Self {
        self.required_snapshot = required_snapshot;
        self
    }

    fn required_artifact_hash(mut self, required_artifact_hash: Option<Hash>) -> Self {
        self.required_artifact_hash = required_artifact_hash;
        self
    }

    fn summary_hash(mut self, summary_hash: Option<Hash>) -> Self {
        self.summary_hash = summary_hash;
        self
    }

    fn preview(mut self, preview: &'static str) -> Self {
        self.preview = preview;
        self
    }
}

fn structured_explanation(fixture: StructuredExplanationFixture) -> ExplanationHandle {
    ExplanationHandle::new(ExplanationHandleInput {
        id: ExplanationHandleId::new(fixture.identity).expect("valid explanation identity"),
        kind: fixture.kind,
        subject: fixture.subject,
        source: fixture.source,
        required_snapshot: fixture.required_snapshot,
        required_artifact_hash: fixture.required_artifact_hash,
        summary_hash: fixture.summary_hash,
        preview: Some(ExplanationPreview::new(
            ExplanationPreviewFormat::PlainText,
            fixture.preview,
        )),
    })
    .expect("valid structured explanation handle")
}

fn snapshot_id(byte: u8) -> BuildSnapshotId {
    let hex = format!("{byte:02x}");
    BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        hex.repeat(32)
    ))
    .expect("test snapshot id is valid")
}

fn source_id(snapshot: BuildSnapshotId) -> SourceId {
    InMemorySessionIdAllocator::new()
        .next_source_id(snapshot)
        .expect("source id allocation succeeds")
}

fn source_pair(snapshot: BuildSnapshotId) -> (SourceId, SourceId) {
    let allocator = InMemorySessionIdAllocator::new();
    (
        allocator
            .next_source_id(snapshot)
            .expect("first source id allocation succeeds"),
        allocator
            .next_source_id(snapshot)
            .expect("second source id allocation succeeds"),
    )
}
