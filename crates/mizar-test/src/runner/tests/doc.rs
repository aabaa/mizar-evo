use crate::doc_fixtures::{builtin_enclosing_fixture, snapshot_id};
use mizar_session::SessionIdAllocator;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

// These are caller-owned structural publication envelopes. Only the witness
// references/payloads come from existing genuine source projectors; envelope
// coordinates and metadata make no producer, currentness, or acceptance claim.
fn doc_published_fixture() -> (
    PathBuf,
    mizar_artifact::manifest::ArtifactManifest,
    Vec<mizar_artifact::verified_artifact::VerifiedArtifact>,
) {
    use mizar_artifact::{
        manifest::*,
        module_summary::SourceRangeSummary,
        proof_witness::ProofStatus,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{
            PublishedArtifactPath, SchemaVersion, artifact_hash_domain, write_published_artifact,
        },
        verified_artifact::*,
    };
    let temp = std::process::Command::new("mktemp")
        .arg("-d")
        .output()
        .unwrap();
    assert!(temp.status.success());
    let root = PathBuf::from(String::from_utf8(temp.stdout).unwrap().trim());
    let (explicit, payloads) = builtin_enclosing_fixture(true);
    for (reference, bytes) in explicit.proof_witnesses.iter().zip(payloads) {
        let path = root.join(&reference.witness_path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    let mut normal = explicit.clone();
    normal.schema_version = SchemaVersion::new(1, 0);
    normal
        .proof_witnesses
        .retain(|w| w.proof_status == ProofStatus::KernelVerified);
    normal.obligations.retain(|o| {
        normal
            .proof_witnesses
            .iter()
            .any(|w| w.obligation_id == o.obligation_id)
    });
    let mut artifacts = vec![normal, explicit];
    let mut entries = Vec::new();
    for (index, artifact) in artifacts.iter_mut().enumerate() {
        artifact.module.module_path = format!("module_{index}");
        artifact.verified_at = Some("2026-10-16T01:02:03Z".into());
        artifact.provenance.cache_key = Some("structural-local-metadata".into());
        let range = SourceRangeSummary {
            start_byte: 0,
            end_byte: 1,
        };
        let diagnostic = ArtifactHashRef::new(
            ArtifactHashClass::Diagnostic,
            "fixture/diagnostic",
            SchemaVersion::new(1, 0),
            mizar_session::hash_text("diagnostic"),
        );
        artifact.exports = vec![VerifiedExport {
            origin_id: "structural-export".into(),
            fully_qualified_name: "fixture::export".into(),
            namespace_path: vec!["fixture".into()],
            visibility: ExportVisibility::Public,
            export_kind: "structural".into(),
            source_range: range,
            rendered_signature: "metadata".into(),
            interface_fingerprint: ArtifactHashRef::new(
                ArtifactHashClass::Interface,
                "fixture/export",
                SchemaVersion::new(1, 0),
                mizar_session::hash_text("export"),
            ),
            proof_status: Some(ExportProofStatus::NotRequired),
            documentation_ref: Some(diagnostic.clone()),
        }];
        artifact.expressions = vec![ExpressionMetadata {
            expression_id: "structural-expression".into(),
            source_range: range,
            expression_kind: "structural".into(),
            rendered_surface: "metadata".into(),
            inferred_type: Some("metadata-type".into()),
            resolved_symbol: Some("fixture::symbol".into()),
            inserted_coercions: vec!["metadata-coercion".into()],
            active_thesis: Some("metadata-thesis".into()),
            overload_resolution: Some(OverloadMetadata {
                root_symbol: "root".into(),
                selected_candidate: "candidate".into(),
                active_refinements: vec!["refinement".into()],
                coercion_summary: Some("coercion".into()),
            }),
        }];
        artifact.diagnostics = vec![ArtifactDiagnostic {
            diagnostic_id: "structural-diagnostic".into(),
            code: "fixture".into(),
            severity: DiagnosticSeverity::Info,
            primary_range: Some(range),
            message_key: "fixture-message".into(),
            rendered_message: "metadata".into(),
            related: vec![DiagnosticRelated {
                source_range: range,
                message_key: "related".into(),
                rendered_message: "related metadata".into(),
            }],
            explanation_ref: Some(diagnostic),
        }];
        artifact.provenance.dependency_artifact_hashes = vec![DependencyArtifactHash {
            module: artifact.module.clone(),
            interface_hash: artifact.exports[0].interface_fingerprint.clone(),
            implementation_hash: Some(ArtifactHashRef::new(
                ArtifactHashClass::Implementation,
                "fixture/dependency",
                SchemaVersion::new(1, 0),
                mizar_session::hash_text("dependency implementation"),
            )),
            artifact_hash: Some(artifact.provenance.lockfile_hash.clone()),
        }];
        artifact
            .obligations
            .sort_by(|a, b| a.obligation_id.cmp(&b.obligation_id));
        artifact
            .proof_witnesses
            .sort_by(|a, b| a.obligation_id.cmp(&b.obligation_id));
        artifact.refresh_hashes().unwrap();
        let json = if index == 0 {
            verified_artifact_json(artifact)
        } else {
            builtin_verified_artifact_json(artifact)
        }
        .unwrap();
        let path = PublishedArtifactPath::new(format!("modules/module_{index}.json")).unwrap();
        let write = write_published_artifact(
            &root,
            &path,
            &json,
            &artifact_hash_domain(VERIFIED_ARTIFACT_SCHEMA_FAMILY, artifact.schema_version),
            &artifact_hash_excluded_paths(),
        )
        .unwrap();
        entries.push(ModuleArtifactEntry {
            module: artifact.module.clone(),
            source_file: artifact.source_file.clone(),
            source_hash: artifact.source_hash,
            artifact_file: path.as_str().into(),
            artifact_hash: ArtifactHashRef::new(
                ArtifactHashClass::Artifact,
                VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                artifact.schema_version,
                write.artifact_hash,
            ),
            interface_hash: ArtifactHashRef::new(
                ArtifactHashClass::Interface,
                VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                artifact.schema_version,
                artifact.interface_hash,
            ),
            implementation_hash: ArtifactHashRef::new(
                ArtifactHashClass::Implementation,
                VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                artifact.schema_version,
                artifact.implementation_hash,
            ),
            module_summary_file: None,
            module_summary_hash: None,
            module_summary_interface_hash: None,
            registration_summary_file: None,
            registration_summary_hash: None,
            registration_interface_hash: None,
            proof_witnesses: artifact
                .proof_witnesses
                .iter()
                .map(|w| ManifestProofWitnessEntry {
                    obligation_id: w.obligation_id.clone(),
                    obligation_fingerprint: w.obligation_fingerprint.clone(),
                    witness_path: w.witness_path.clone(),
                    witness_artifact_hash: w.witness_artifact_hash.clone(),
                })
                .collect(),
            diagnostics_hash: None,
        });
    }
    let manifest = ArtifactManifest {
        schema_version: SchemaVersion::new(1, 0),
        package: PackageIdentity {
            package_id: artifacts[0].module.package_id.clone(),
            package_version: None,
            lockfile_identity: None,
        },
        artifact_root: "artifacts".into(),
        lockfile_hash: artifacts[0].provenance.lockfile_hash.clone(),
        toolchain: artifacts[0].provenance.toolchain.clone(),
        language_edition: "2026".into(),
        verifier_config_hash: artifacts[0].provenance.verifier_config_hash.clone(),
        modules: entries,
        // Deliberately absent development file must not be loaded by this facade.
        development_artifacts: vec![DevelopmentArtifactEntry {
            kind: "structural".into(),
            path: "development/absent.json".into(),
            artifact_hash: Some(artifacts[0].provenance.lockfile_hash.clone()),
            diagnostic_hash: None,
            related_module: None,
        }],
        provenance: ManifestProvenance {
            generated_by: "caller-structural-fixture".into(),
            manifest_policy: "test".into(),
            transaction_format: "test".into(),
        },
    };
    write_manifest_file(&root, &manifest).unwrap();
    (root, manifest, artifacts)
}

fn doc_export_index_publish(
    root: &std::path::Path,
    manifest: &mut mizar_artifact::manifest::ArtifactManifest,
    artifacts: &mut [mizar_artifact::verified_artifact::VerifiedArtifact],
) -> mizar_session::Hash {
    use mizar_artifact::{manifest::write_manifest_file, store::*, verified_artifact::*};
    manifest.modules = artifacts
        .iter_mut()
        .enumerate()
        .map(|(index, artifact)| {
            artifact.refresh_hashes().unwrap();
            let json = if artifact.schema_version == SchemaVersion::new(2, 0) {
                builtin_verified_artifact_json(artifact)
            } else {
                verified_artifact_json(artifact)
            }
            .unwrap();
            let path = PublishedArtifactPath::new(format!("modules/index_{index}.json")).unwrap();
            let write = write_published_artifact(
                root,
                &path,
                &json,
                &artifact_hash_domain(VERIFIED_ARTIFACT_SCHEMA_FAMILY, artifact.schema_version),
                &artifact_hash_excluded_paths(),
            )
            .unwrap();
            let mut entry = manifest
                .modules
                .iter()
                .find(|entry| entry.artifact_hash.schema_version == artifact.schema_version)
                .unwrap()
                .clone();
            entry.module = artifact.module.clone();
            entry.artifact_file = path.as_str().into();
            entry.artifact_hash.digest = write.artifact_hash;
            entry.interface_hash.digest = artifact.interface_hash;
            entry.implementation_hash.digest = artifact.implementation_hash;
            entry
        })
        .collect();
    write_manifest_file(root, manifest).unwrap().artifact_hash
}

fn doc_module_summaries_fixture() -> (
    PathBuf,
    mizar_artifact::manifest::ArtifactManifest,
    Vec<mizar_artifact::module_summary::ModuleSummary>,
) {
    use mizar_artifact::{
        manifest::write_manifest_file,
        module_summary::*,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::*,
    };
    let (root, mut manifest, artifacts) = doc_published_fixture();
    let mut summaries = Vec::new();
    for (index, (entry, artifact)) in manifest.modules.iter_mut().zip(artifacts).enumerate() {
        // Sidecar records are caller-owned structural metadata, not producer evidence.
        let mut summary = ModuleSummary {
            schema_version: current_schema_version(),
            module: artifact.module,
            source_hash: artifact.source_hash,
            interface_hash: mizar_session::hash_text("unrefreshed"),
            exported_symbols: Vec::new(),
            exported_labels: Vec::new(),
            lexical_summary: ModuleLexicalSummary {
                schema_version: "caller-lexical-v1".into(),
                fingerprint: (index == 0).then(|| mizar_session::hash_text("lexical")),
                contributions: Vec::new(),
            },
            reexports: Vec::new(),
            dependency_interfaces: Vec::new(),
        };
        for (ordinal, name) in ["Alpha", "Zulu"].into_iter().enumerate() {
            let range = SourceRangeSummary {
                start_byte: ordinal as u64,
                end_byte: ordinal as u64 + 1,
            };
            let mut dependency = summary.module.clone();
            dependency.module_path = format!("dependency_{ordinal}");
            summary.exported_symbols.push(ExportedSymbolSummary {
                origin_id: format!("origin-{}", 1 - ordinal),
                fully_qualified_name: format!("caller::{name}"),
                namespace_path: vec!["caller".into(), name.into()],
                visibility: "public".into(),
                declaration_kind: "structural".into(),
                source_range: range,
                rendered_signature: format!("uninterpreted {name}"),
                interface_fingerprint: mizar_session::hash_text(name),
                proof_status: (ordinal == 0).then_some(ProofStatusSummary::NotRequired),
            });
            summary.exported_labels.push(ExportedLabelSummary {
                origin_id: format!("label-{ordinal}"),
                label: "same-label".into(),
                owner_fully_qualified_name: "caller::unjoined-owner".into(),
                visibility: "public".into(),
                source_range: range,
                target_kind: format!("caller-{name}"),
            });
            summary
                .lexical_summary
                .contributions
                .push(LexicalContributionSummary {
                    kind: "notation".into(),
                    key: name.into(),
                    payload: format!("caller payload {name}"),
                });
            summary.reexports.push(ModuleReexportSummary {
                target_module: dependency.clone(),
                target_item_origin_id: (ordinal == 0).then(|| "caller-target".into()),
                exported_name: (ordinal == 0).then(|| "caller-name".into()),
                provenance_origin_id: (ordinal == 0).then(|| "caller-provenance".into()),
            });
            summary.dependency_interfaces.push(DependencyInterfaceRef {
                module: dependency,
                interface_hash: mizar_session::hash_text(name),
            });
        }
        summary.refresh_interface_hash().unwrap();
        let path = PublishedArtifactPath::new(format!("summaries/module_{index}.json")).unwrap();
        let write = write_published_artifact(
            &root,
            &path,
            &module_summary_json(&summary).unwrap(),
            &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version),
            &[],
        )
        .unwrap();
        entry.module_summary_file = Some(path.as_str().into());
        entry.module_summary_hash = Some(ArtifactHashRef::new(
            ArtifactHashClass::Artifact,
            MODULE_SUMMARY_SCHEMA_FAMILY,
            summary.schema_version,
            write.artifact_hash,
        ));
        entry.module_summary_interface_hash = Some(ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            MODULE_SUMMARY_SCHEMA_FAMILY,
            summary.schema_version,
            summary.interface_hash,
        ));
        summaries.push(summary);
    }
    write_manifest_file(&root, &manifest).unwrap();
    (root, manifest, summaries)
}

#[test]
fn doc_published_profiles_order_and_typed_preservation() {
    use mizar_artifact::{manifest::*, store::SchemaVersion};
    use mizar_doc::artifact_reader::read_published_artifacts;
    let (root, manifest, artifacts) = doc_published_fixture();
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(
            manifest
                .modules
                .iter()
                .map(|entry| entry.artifact_file.clone()),
        )
        .chain(
            manifest.modules[1]
                .proof_witnesses
                .iter()
                .map(|w| w.witness_path.clone()),
        )
        .collect::<Vec<_>>();
    let bytes_before = paths
        .iter()
        .map(|path| std::fs::read(root.join(path)).unwrap())
        .collect::<Vec<_>>();
    let expected = read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap();
    let actual = read_published_artifacts(&root, expected.artifact_hash).unwrap();
    assert_eq!(actual, (expected, artifacts.clone()));
    assert_eq!(
        actual
            .1
            .iter()
            .map(|a| a.schema_version)
            .collect::<Vec<_>>(),
        vec![SchemaVersion::new(1, 0), SchemaVersion::new(2, 0)]
    );
    assert_eq!(
        actual
            .1
            .iter()
            .map(|a| a.module.module_path.as_str())
            .collect::<Vec<_>>(),
        vec!["module_0", "module_1"]
    );
    assert_eq!(
        paths
            .iter()
            .map(|path| std::fs::read(root.join(path)).unwrap())
            .collect::<Vec<_>>(),
        bytes_before
    );
    assert!(!root.join("development/absent.json").exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_published_rejects_bound_hashes_versions_and_coverage() {
    use mizar_artifact::{
        manifest::*,
        store::{
            CanonicalJson, SchemaVersion, StoreIoError, artifact_hash_domain, canonical_json_bytes,
        },
        verified_artifact::*,
    };
    use mizar_doc::artifact_reader::read_published_artifacts;
    let (root, manifest, artifacts) = doc_published_fixture();
    let initial = read_manifest_file(&root, Default::default()).unwrap();
    assert!(
        matches!(read_published_artifacts(&root, mizar_session::hash_text("wrong publication")),
        Err(ManifestError::StoreIo(StoreIoError::ArtifactHashMismatch { path, .. })) if path == "artifact-manifest.json")
    );
    // Every mutated manifest gets its actual public store hash; stale outer hashes
    // cannot mask the selected reference guard. Module 0 remains valid throughout.
    for index in 0..11 {
        let mut bad = manifest.clone();
        let entry = &mut bad.modules[1];
        match index {
            0 => entry.artifact_hash.digest = mizar_session::hash_text("wrong store hash"),
            1 => entry.source_file = "src/other.miz".into(),
            2 => entry.source_hash = mizar_session::hash_text("wrong source hash"),
            3 => entry.module.module_path = "module_2".into(),
            4 => entry.interface_hash.digest = mizar_session::hash_text("wrong interface"),
            5 => {
                entry.implementation_hash.digest = mizar_session::hash_text("wrong implementation")
            }
            6 => {
                entry.proof_witnesses.pop();
            }
            7 => entry.proof_witnesses[0].witness_path = "proof-witnesses/other.bin".into(),
            _ => {
                let version = match index {
                    8 => SchemaVersion::new(1, 0),
                    9 => SchemaVersion::new(2, 1),
                    _ => SchemaVersion::new(9, 0),
                };
                entry.artifact_hash.schema_version = version;
                entry.interface_hash.schema_version = version;
                entry.implementation_hash.schema_version = version;
                entry.artifact_hash.digest =
                    artifact_hash_domain(VERIFIED_ARTIFACT_SCHEMA_FAMILY, version).hash(
                        &builtin_verified_artifact_json(&artifacts[1]).unwrap(),
                        &artifact_hash_excluded_paths(),
                    );
            }
        }
        let write = write_manifest_file(&root, &bad).unwrap();
        let before = std::fs::read(root.join("artifact-manifest.json")).unwrap();
        let error = read_published_artifacts(&root, write.artifact_hash).unwrap_err();
        let valid = match (index, &error) {
            (0, ManifestError::StoreIo(StoreIoError::ArtifactHashMismatch { path, .. })) => {
                path == "modules/module_1.json"
            }
            (1 | 2, ManifestError::ReferencedArtifactMismatch { path, field, .. }) => {
                path == "modules/module_1.json"
                    && field
                        == if index == 1 {
                            "source_file"
                        } else {
                            "source_hash"
                        }
            }
            (3..=5 | 8..=10, ManifestError::VerifiedArtifact { path, error }) => {
                path == "modules/module_1.json"
                    && matches!(
                        (index, error.as_ref()),
                        (3, VerifiedArtifactError::ModuleIdentityMismatch { .. })
                            | (
                                4,
                                VerifiedArtifactError::ExpectedInterfaceHashMismatch { .. }
                            )
                            | (
                                5,
                                VerifiedArtifactError::ExpectedImplementationHashMismatch { .. }
                            )
                            | (8..=10, VerifiedArtifactError::SchemaVersion(_))
                    )
            }
            (6 | 7, ManifestError::WitnessCoverageMismatch { module, .. }) => {
                module.contains("module_1")
            }
            _ => false,
        };
        assert!(valid, "case {index}: {error:?}");
        assert_eq!(
            std::fs::read(root.join("artifact-manifest.json")).unwrap(),
            before
        );
    }
    // Bind the actual malformed inner value to its actual store hash, isolating
    // public codec schema validation from publication-integrity checks.
    let mut json = builtin_verified_artifact_json(&artifacts[1]).unwrap();
    let CanonicalJson::Object(fields) = &mut json else {
        unreachable!()
    };
    fields.insert("schema_version".into(), CanonicalJson::string("2.1"));
    let mut bad = manifest.clone();
    bad.modules[1].artifact_hash.digest =
        artifact_hash_domain(VERIFIED_ARTIFACT_SCHEMA_FAMILY, SchemaVersion::new(2, 0))
            .hash(&json, &artifact_hash_excluded_paths());
    std::fs::write(
        root.join(&bad.modules[1].artifact_file),
        canonical_json_bytes(&json),
    )
    .unwrap();
    let write = write_manifest_file(&root, &bad).unwrap();
    assert!(
        matches!(read_published_artifacts(&root, write.artifact_hash), Err(ManifestError::VerifiedArtifact { path, error })
        if path == "modules/module_1.json" && matches!(*error, VerifiedArtifactError::SchemaVersion(_)))
    );
    let mut json = artifact_manifest_json(&manifest).unwrap();
    let CanonicalJson::Object(fields) = &mut json else {
        unreachable!()
    };
    fields.insert("schema_version".into(), CanonicalJson::string("2.0"));
    std::fs::write(
        root.join("artifact-manifest.json"),
        canonical_json_bytes(&json),
    )
    .unwrap();
    assert!(matches!(
        read_published_artifacts(&root, initial.artifact_hash),
        Err(ManifestError::SchemaVersion(_))
    ));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_published_missing_malformed_unsafe_and_witness_files() {
    use mizar_artifact::{
        manifest::*,
        store::{CanonicalJson, PublishedPathError, StoreIoError, canonical_json_bytes},
    };
    use mizar_doc::artifact_reader::read_published_artifacts;
    let (root, manifest, _) = doc_published_fixture();
    let hash = read_manifest_file(&root, Default::default())
        .unwrap()
        .artifact_hash;
    let targets = [
        "artifact-manifest.json",
        "modules/module_1.json",
        manifest.modules[1].proof_witnesses[0].witness_path.as_str(),
    ];
    for (index, relative) in targets.iter().enumerate() {
        let path = root.join(relative);
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(
            matches!(
                read_published_artifacts(&root, hash),
                Err(ManifestError::StoreIo(StoreIoError::Io {
                    kind: std::io::ErrorKind::NotFound,
                    ..
                }))
            ),
            "missing {relative}"
        );
        std::fs::write(&path, &bytes).unwrap();
        if index < 2 {
            for (bad, utf8) in [(b"{".as_slice(), false), (b"\xff".as_slice(), true)] {
                std::fs::write(&path, bad).unwrap();
                let error = read_published_artifacts(&root, hash).unwrap_err();
                assert!(
                    matches!((&error, utf8),
                    (ManifestError::StoreIo(StoreIoError::InvalidUtf8 { path, .. }), true) |
                    (ManifestError::StoreIo(StoreIoError::CorruptCanonicalJson { path, .. }), false) if path == relative),
                    "{error:?}"
                );
                assert_eq!(std::fs::read(&path).unwrap(), bad);
            }
            std::fs::write(&path, &bytes).unwrap();
        }
        #[cfg(unix)]
        {
            let outside = root.with_extension(format!("outside-{index}"));
            std::fs::write(&outside, &bytes).unwrap();
            std::fs::remove_file(&path).unwrap();
            std::os::unix::fs::symlink(&outside, &path).unwrap();
            assert!(matches!(
                read_published_artifacts(&root, hash),
                Err(ManifestError::StoreIo(StoreIoError::Path { .. }))
            ));
            assert_eq!(std::fs::read(&outside).unwrap(), bytes);
            std::fs::remove_file(&path).unwrap();
            std::fs::remove_file(outside).unwrap();
            std::fs::write(&path, &bytes).unwrap();
        }
    }
    // Raw canonical JSON is intentional: the public writer rejects unsafe paths.
    for (field, unsafe_path) in [
        ("artifact_file", "../escape.json"),
        ("artifact_file", "/absolute.json"),
        ("witness_path", "../escape.bin"),
    ] {
        let mut json = artifact_manifest_json(&manifest).unwrap();
        let CanonicalJson::Object(fields) = &mut json else {
            unreachable!()
        };
        let CanonicalJson::Array(modules) = fields.get_mut("modules").unwrap() else {
            unreachable!()
        };
        let CanonicalJson::Object(entry) = &mut modules[1] else {
            unreachable!()
        };
        if field == "witness_path" {
            let CanonicalJson::Array(witnesses) = entry.get_mut("proof_witnesses").unwrap() else {
                unreachable!()
            };
            let CanonicalJson::Object(witness) = &mut witnesses[0] else {
                unreachable!()
            };
            witness.insert(field.into(), CanonicalJson::string(unsafe_path));
        } else {
            entry.insert(field.into(), CanonicalJson::string(unsafe_path));
        }
        let bytes = canonical_json_bytes(&json);
        std::fs::write(root.join("artifact-manifest.json"), &bytes).unwrap();
        let error = read_published_artifacts(&root, hash).unwrap_err();
        assert!(
            matches!(&error, ManifestError::InvalidField { path, reason }
                if path == if field == "witness_path" { "$.modules[1].proof_witnesses[0].witness_path" } else { "$.modules[1].artifact_file" }
                && reason == &if unsafe_path.starts_with('/') { PublishedPathError::Absolute } else { PublishedPathError::ParentSegment }.to_string()),
            "{error:?}"
        );
        assert_eq!(
            std::fs::read(root.join("artifact-manifest.json")).unwrap(),
            bytes
        );
    }
    write_manifest_file(&root, &manifest).unwrap();
    assert!(read_published_artifacts(&root, hash).is_ok());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_export_index_profiles_fqn_order_and_complete_preservation() {
    use mizar_artifact::manifest::{ManifestFileReadOptions, read_manifest_file};
    use mizar_doc::doc_build::read_published_export_index;
    let (root, mut manifest, mut artifacts) = doc_published_fixture();
    // Genuine witness payloads come from the old fixture; export metadata is caller-owned.
    let mut expected = std::collections::BTreeMap::new();
    for artifact in &mut artifacts {
        let mut zulu = artifact.exports[0].clone();
        zulu.origin_id = "a-origin".into();
        zulu.fully_qualified_name = "fixture::Zulu".into();
        let mut alpha = zulu.clone();
        alpha.origin_id = "z-origin".into();
        alpha.fully_qualified_name = "fixture::Alpha".into();
        alpha.namespace_path = vec!["caller".into(), "nested".into()];
        alpha.export_kind = "caller-kind".into();
        alpha.rendered_signature = "caller signature with uninterpreted text".into();
        artifact.exports = vec![zulu.clone(), alpha.clone()];
        expected.insert(artifact.module.clone(), vec![alpha, zulu]);
    }
    let hash = doc_export_index_publish(&root, &mut manifest, &mut artifacts);
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(manifest.modules.iter().map(|m| m.artifact_file.clone()))
        .chain(
            manifest.modules[1]
                .proof_witnesses
                .iter()
                .map(|w| w.witness_path.clone()),
        )
        .collect::<Vec<_>>();
    let before = paths
        .iter()
        .map(|path| std::fs::read(root.join(path)).unwrap())
        .collect::<Vec<_>>();
    let expected_manifest = read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap();
    assert_eq!(
        read_published_export_index(&root, hash).unwrap(),
        (expected_manifest, expected)
    );
    assert_eq!(
        paths
            .iter()
            .map(|path| std::fs::read(root.join(path)).unwrap())
            .collect::<Vec<_>>(),
        before
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_export_index_full_identity_duplicates_and_absent_metadata() {
    use mizar_artifact::{
        module_summary::ModuleSummaryIdentity, verified_artifact::ExportVisibility,
    };
    use mizar_doc::doc_build::read_published_export_index;
    let (root, mut manifest, originals) = doc_published_fixture();
    manifest.package.package_id = "outer-publication".into();
    // These caller-owned identity constants state existing tuple/string order,
    // including lexical 1.10 before 1.2; every module has the same path.
    let identities = [
        ("package-a", None, None, "2026"),
        ("package-a", None, None, "2027"),
        ("package-a", None, Some("lock-a"), "2026"),
        ("package-a", None, Some("lock-b"), "2026"),
        ("package-a", Some("1.10"), None, "2026"),
        ("package-a", Some("1.2"), None, "2026"),
        ("package-b", None, None, "2026"),
    ]
    .map(|(package, version, lock, edition)| ModuleSummaryIdentity {
        package_id: package.into(),
        package_version: version.map(str::to_owned),
        lockfile_identity: lock.map(str::to_owned),
        module_path: "same_path".into(),
        language_edition: edition.into(),
    });
    let mut first = originals[0].exports[0].clone();
    first.origin_id = "a-origin".into();
    first.fully_qualified_name = "fixture::duplicate".into();
    first.visibility = ExportVisibility::Reexported;
    first.proof_status = None;
    first.documentation_ref = None;
    let mut last = first.clone();
    last.origin_id = "z-origin".into();
    last.visibility = ExportVisibility::Public;
    last.documentation_ref = originals[0].exports[0].documentation_ref.clone();
    let mut artifacts = identities
        .iter()
        .rev()
        .map(|identity| {
            let mut artifact = originals[0].clone();
            artifact.module = identity.clone();
            artifact.exports = vec![first.clone(), last.clone()];
            artifact
        })
        .collect::<Vec<_>>();
    let hash = doc_export_index_publish(&root, &mut manifest, &mut artifacts);
    let (read, index) = read_published_export_index(&root, hash).unwrap();
    assert_eq!(read.manifest.package, manifest.package);
    assert_eq!(index.keys().cloned().collect::<Vec<_>>(), identities);
    for identity in &identities {
        assert_ne!(identity.package_id, read.manifest.package.package_id);
        assert_eq!(index[identity], vec![first.clone(), last.clone()]);
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_export_index_empty_inputs_delegated_errors_and_file_preservation() {
    use mizar_artifact::{manifest::*, store::StoreIoError};
    use mizar_doc::doc_build::read_published_export_index;
    let (root, mut manifest, mut artifacts) = doc_published_fixture();
    for artifact in &mut artifacts {
        artifact.exports.clear();
    }
    let hash = doc_export_index_publish(&root, &mut manifest, &mut artifacts);
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(manifest.modules.iter().map(|m| m.artifact_file.clone()))
        .chain(
            manifest.modules[1]
                .proof_witnesses
                .iter()
                .map(|w| w.witness_path.clone()),
        )
        .collect::<Vec<_>>();
    let before = paths
        .iter()
        .map(|path| std::fs::read(root.join(path)).unwrap())
        .collect::<Vec<_>>();
    let (read, index) = read_published_export_index(&root, hash).unwrap();
    assert_eq!(read.manifest, manifest);
    assert_eq!(index.len(), artifacts.len());
    for artifact in &artifacts {
        assert_eq!(index.get(&artifact.module), Some(&Vec::new()));
    }
    assert!(matches!(
        read_published_export_index(&root, mizar_session::hash_text("wrong publication")),
        Err(ManifestError::StoreIo(StoreIoError::ArtifactHashMismatch { path, .. }))
            if path == "artifact-manifest.json"
    ));
    let missing = root.join(&manifest.modules[1].artifact_file);
    let nested_bytes = std::fs::read(&missing).unwrap();
    std::fs::remove_file(&missing).unwrap();
    assert!(matches!(
        read_published_export_index(&root, hash),
        Err(ManifestError::StoreIo(StoreIoError::Io {
            kind: std::io::ErrorKind::NotFound,
            ..
        }))
    ));
    assert!(!missing.exists());
    std::fs::write(&missing, nested_bytes).unwrap();
    assert_eq!(
        paths
            .iter()
            .map(|path| std::fs::read(root.join(path)).unwrap())
            .collect::<Vec<_>>(),
        before
    );
    manifest.modules.clear();
    let hash = write_manifest_file(&root, &manifest).unwrap().artifact_hash;
    let before = std::fs::read(root.join("artifact-manifest.json")).unwrap();
    let (read, index) = read_published_export_index(&root, hash).unwrap();
    assert_eq!(read.manifest, manifest);
    assert!(index.is_empty());
    assert_eq!(
        std::fs::read(root.join("artifact-manifest.json")).unwrap(),
        before
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_native_source_genuine_artifact_hash_and_preserved_bytes() {
    use mizar_doc::artifact_reader::read_native_disk_source;
    let (root, manifest, artifacts) = doc_published_fixture();
    let original = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/miz/fail/overload/fail_advanced_semantics_overload_ambiguous_candidates_001.miz")).unwrap();
    let expected_text = std::str::from_utf8(&original).unwrap().to_owned();
    let path = root.join("src/source.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, &original).unwrap();
    let publication_paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(manifest.modules.iter().map(|m| m.artifact_file.clone()))
        .chain(
            manifest.modules[1]
                .proof_witnesses
                .iter()
                .map(|w| w.witness_path.clone()),
        )
        .collect::<Vec<_>>();
    let publication_before = publication_paths
        .iter()
        .map(|p| std::fs::read(root.join(p)).unwrap())
        .collect::<Vec<_>>();
    for (artifact, requested) in artifacts
        .iter()
        .zip([PathBuf::from("src/source.miz"), path.clone()])
    {
        let expected_hash = artifact.source_hash;
        assert_eq!(
            read_native_disk_source(&root, requested, expected_hash).unwrap(),
            Some((expected_text.clone(), None))
        );
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }
    assert_eq!(
        publication_paths
            .iter()
            .map(|p| std::fs::read(root.join(p)).unwrap())
            .collect::<Vec<_>>(),
        publication_before
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_native_source_literal_normalization_and_complete_loading_maps() {
    use mizar_doc::artifact_reader::read_native_disk_source;
    use mizar_session::{
        hash_text,
        source_map::{LoadingMapSegment::*, TextRange},
    };
    let (root, _, _) = doc_published_fixture();
    let path = root.join("src/source.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let cases = [
        ("", "", None),
        ("λ\r\u{feff}z\n", "λ\r\u{feff}z\n", None),
        (
            "\u{feff}",
            "",
            Some(vec![
                RemovedLeadingBom {
                    original: TextRange { start: 0, end: 3 },
                },
                Original {
                    loaded: TextRange { start: 0, end: 0 },
                    original: TextRange { start: 3, end: 3 },
                },
            ]),
        ),
        (
            "\u{feff}\u{feff}λ",
            "\u{feff}λ",
            Some(vec![
                RemovedLeadingBom {
                    original: TextRange { start: 0, end: 3 },
                },
                Original {
                    loaded: TextRange { start: 0, end: 5 },
                    original: TextRange { start: 3, end: 8 },
                },
            ]),
        ),
        (
            "\r\n\r\n",
            "\n\n",
            Some(vec![
                NormalizedNewline {
                    loaded: TextRange { start: 0, end: 1 },
                    original: TextRange { start: 0, end: 2 },
                },
                NormalizedNewline {
                    loaded: TextRange { start: 1, end: 2 },
                    original: TextRange { start: 2, end: 4 },
                },
            ]),
        ),
        (
            "\r\nλ",
            "\nλ",
            Some(vec![
                NormalizedNewline {
                    loaded: TextRange { start: 0, end: 1 },
                    original: TextRange { start: 0, end: 2 },
                },
                Original {
                    loaded: TextRange { start: 1, end: 3 },
                    original: TextRange { start: 2, end: 4 },
                },
            ]),
        ),
        (
            "\u{feff}λ\r\nz\r\u{feff}\r\n",
            "λ\nz\r\u{feff}\n",
            Some(vec![
                RemovedLeadingBom {
                    original: TextRange { start: 0, end: 3 },
                },
                Original {
                    loaded: TextRange { start: 0, end: 2 },
                    original: TextRange { start: 3, end: 5 },
                },
                NormalizedNewline {
                    loaded: TextRange { start: 2, end: 3 },
                    original: TextRange { start: 5, end: 7 },
                },
                Original {
                    loaded: TextRange { start: 3, end: 8 },
                    original: TextRange { start: 7, end: 12 },
                },
                NormalizedNewline {
                    loaded: TextRange { start: 8, end: 9 },
                    original: TextRange { start: 12, end: 14 },
                },
            ]),
        ),
    ];
    for (raw, expected_text, expected_map) in cases {
        let expected_hash = hash_text(expected_text);
        std::fs::write(&path, raw).unwrap();
        assert_eq!(
            read_native_disk_source(&root, "src/source.miz", expected_hash).unwrap(),
            Some((expected_text.to_owned(), expected_map)),
            "{raw:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), raw.as_bytes());
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_native_source_absence_typed_errors_and_edit_restore() {
    use mizar_doc::artifact_reader::read_native_disk_source;
    use mizar_session::source::SourcePathError;
    use std::io::ErrorKind;
    let (root, _, artifacts) = doc_published_fixture();
    let original_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/miz/fail/overload/fail_advanced_semantics_overload_ambiguous_candidates_001.miz");
    let original = std::fs::read(&original_path).unwrap();
    let expected_hash = artifacts[1].source_hash;
    let path = root.join("src/source.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    assert_eq!(
        read_native_disk_source(&root, "src/source.miz", expected_hash).unwrap(),
        None
    );
    assert!(!path.exists());
    let missing_root = root.join("absent");
    let error =
        read_native_disk_source(&missing_root, "src/source.miz", expected_hash).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert_eq!(
        error.get_ref().unwrap().downcast_ref::<SourcePathError>(),
        Some(&SourcePathError::PackageRootUnavailable {
            path: missing_root,
            kind: ErrorKind::NotFound
        })
    );
    let canonical_root = std::fs::canonicalize(&root).unwrap();
    let bad_extension = root.join("src/source.txt");
    std::fs::write(&bad_extension, &original).unwrap();
    let error = read_native_disk_source(&root, "src/source.txt", expected_hash).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(
        error.get_ref().unwrap().downcast_ref::<SourcePathError>(),
        Some(&SourcePathError::UnsupportedExtension {
            path: canonical_root.join("src/source.txt")
        })
    );
    let error = read_native_disk_source(&root, &original_path, expected_hash).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(
        error.get_ref().unwrap().downcast_ref::<SourcePathError>(),
        Some(&SourcePathError::OutsidePackageRoot {
            package_root: canonical_root.clone(),
            path: std::fs::canonicalize(&original_path).unwrap()
        })
    );
    std::fs::write(&path, &original).unwrap();
    let blocked = "src/source.miz/child.miz";
    let kind = std::fs::canonicalize(root.join(blocked))
        .unwrap_err()
        .kind();
    assert_ne!(kind, ErrorKind::NotFound);
    let error = read_native_disk_source(&root, blocked, expected_hash).unwrap_err();
    assert_eq!(error.kind(), kind);
    assert_eq!(
        error.get_ref().unwrap().downcast_ref::<SourcePathError>(),
        Some(&SourcePathError::SourcePathUnavailable {
            path: canonical_root.join(blocked),
            kind
        })
    );
    let directory = root.join("src/directory.miz");
    std::fs::create_dir(&directory).unwrap();
    let expected_error = std::fs::read(&directory).unwrap_err();
    let error = read_native_disk_source(&root, "src/directory.miz", expected_hash).unwrap_err();
    assert_eq!(error.kind(), expected_error.kind());
    assert_eq!(error.raw_os_error(), expected_error.raw_os_error());
    assert!(error.get_ref().is_none());
    std::fs::write(&path, [0xff]).unwrap();
    let error = read_native_disk_source(&root, "src/source.miz", expected_hash).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    let utf8 = error
        .get_ref()
        .unwrap()
        .downcast_ref::<std::str::Utf8Error>()
        .unwrap();
    assert_eq!(utf8.valid_up_to(), 0);
    assert_eq!(utf8.error_len(), Some(1));
    assert_eq!(std::fs::read(&path).unwrap(), [0xff]);
    let mut edited = original.clone();
    edited.extend_from_slice(b"\n:: edited source\n");
    std::fs::write(&path, &edited).unwrap();
    assert_eq!(
        read_native_disk_source(&root, "src/source.miz", expected_hash)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(std::fs::read(&path).unwrap(), edited);
    std::fs::write(&path, &original).unwrap();
    assert_eq!(
        read_native_disk_source(&root, "src/source.miz", expected_hash).unwrap(),
        Some((String::from_utf8(original.clone()).unwrap(), None))
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_module_summaries_complete_fields_vector_order_replay_and_purity() {
    use mizar_artifact::{manifest::*, module_summary::*, store::*};
    use mizar_doc::{
        artifact_reader::read_published_artifacts, doc_build::read_published_module_summary_index,
    };
    let (root, manifest, summaries) = doc_module_summaries_fixture();
    let selected = read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap();
    let hash = selected.artifact_hash;
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(manifest.modules.iter().flat_map(|entry| {
            std::iter::once(entry.artifact_file.clone())
                .chain(entry.module_summary_file.clone())
                .chain(entry.proof_witnesses.iter().map(|w| w.witness_path.clone()))
        }))
        .collect::<Vec<_>>();
    let before = paths
        .iter()
        .map(|p| std::fs::read(root.join(p)).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(read_published_artifacts(&root, hash).unwrap().0, selected);
    let mut expected = std::collections::BTreeMap::new();
    for (entry, summary) in manifest.modules.iter().zip(summaries) {
        let path = PublishedArtifactPath::new(entry.module_summary_file.as_ref().unwrap()).unwrap();
        let domain = artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version);
        let original = read_published_artifact(
            &root,
            &path,
            PublishedArtifactReadOptions {
                artifact_hash_domain: Some(&domain),
                hash_excluded_paths: &[],
                expected_artifact_hash: Some(entry.module_summary_hash.as_ref().unwrap().digest),
            },
        )
        .unwrap();
        assert_eq!(
            read_module_summary(&original.value, ModuleSummaryReadOptions::default()).unwrap(),
            summary
        );
        assert_eq!(summary.exported_labels.len(), 2);
        assert_eq!(
            summary.exported_labels[0].label,
            summary.exported_labels[1].label
        );
        assert_ne!(
            summary.exported_labels[0].origin_id,
            summary.exported_labels[1].origin_id
        );
        expected.insert(summary.module.clone(), Some(summary));
    }
    for _ in 0..2 {
        assert_eq!(
            read_published_module_summary_index(&root, hash).unwrap(),
            (selected.clone(), expected.clone())
        );
    }
    assert_eq!(
        paths
            .iter()
            .map(|p| std::fs::read(root.join(p)).unwrap())
            .collect::<Vec<_>>(),
        before
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_module_summaries_full_identity_absence_empty_labels_modules_and_publication() {
    use mizar_artifact::{manifest::*, module_summary::*, store::*};
    use mizar_doc::{
        artifact_reader::read_published_artifacts, doc_build::read_published_module_summary_index,
    };
    let (root, mut manifest, mut summaries) = doc_module_summaries_fixture();
    let selected = read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap();
    let originals = read_published_artifacts(&root, selected.artifact_hash)
        .unwrap()
        .1;
    let identities = [
        ("package-a", None, None, "2026"),
        ("package-a", None, None, "2027"),
        ("package-a", None, Some("lock-a"), "2026"),
        ("package-a", None, Some("lock-b"), "2026"),
        ("package-a", Some("1.10"), None, "2026"),
        ("package-a", Some("1.2"), None, "2026"),
        ("package-b", None, None, "2026"),
    ]
    .map(|(package, version, lock, edition)| ModuleSummaryIdentity {
        package_id: package.into(),
        package_version: version.map(str::to_owned),
        lockfile_identity: lock.map(str::to_owned),
        module_path: "same_path".into(),
        language_edition: edition.into(),
    });
    for entry in &mut manifest.modules {
        entry.module_summary_file = None;
        entry.module_summary_hash = None;
        entry.module_summary_interface_hash = None;
    }
    let mut artifacts = identities
        .iter()
        .rev()
        .map(|identity| {
            let mut artifact = originals[0].clone();
            artifact.module = identity.clone();
            artifact.exports.clear();
            artifact
        })
        .collect::<Vec<_>>();
    doc_export_index_publish(&root, &mut manifest, &mut artifacts);
    let empty = &mut summaries[0];
    empty.module = identities[0].clone();
    empty.exported_symbols.clear();
    empty.exported_labels.clear();
    empty.lexical_summary.fingerprint = None;
    empty.lexical_summary.contributions.clear();
    empty.reexports.clear();
    empty.dependency_interfaces.clear();
    empty.refresh_interface_hash().unwrap();
    let path = PublishedArtifactPath::new("summaries/empty.json").unwrap();
    let write = write_published_artifact(
        &root,
        &path,
        &module_summary_json(empty).unwrap(),
        &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, empty.schema_version),
        &[],
    )
    .unwrap();
    let entry = manifest
        .modules
        .iter_mut()
        .find(|e| e.module == identities[0])
        .unwrap();
    entry.module_summary_file = Some(path.as_str().into());
    entry.module_summary_hash = selected.manifest.modules[0].module_summary_hash.clone();
    entry.module_summary_hash.as_mut().unwrap().digest = write.artifact_hash;
    entry.module_summary_interface_hash = selected.manifest.modules[0]
        .module_summary_interface_hash
        .clone();
    entry.module_summary_interface_hash.as_mut().unwrap().digest = empty.interface_hash;
    manifest.package.package_id = "outer-publication".into();
    let hash = write_manifest_file(&root, &manifest).unwrap().artifact_hash;
    let (read, index) = read_published_module_summary_index(&root, hash).unwrap();
    assert_eq!(
        read,
        read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap()
    );
    assert_eq!(index.keys().cloned().collect::<Vec<_>>(), identities);
    assert_eq!(index[&identities[0]], Some(empty.clone()));
    for identity in &identities[1..] {
        assert_eq!(index.get(identity), Some(&None));
    }
    manifest.modules.clear();
    let hash = write_manifest_file(&root, &manifest).unwrap().artifact_hash;
    let (read, index) = read_published_module_summary_index(&root, hash).unwrap();
    assert_eq!(
        read,
        read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap()
    );
    assert!(index.is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_module_summaries_delegated_refusals_preserve_errors_and_bytes() {
    use mizar_artifact::{manifest::*, module_summary::*, store::*};
    use mizar_doc::{
        artifact_reader::read_published_artifacts, doc_build::read_published_module_summary_index,
    };
    let (root, manifest, summaries) = doc_module_summaries_fixture();
    let path =
        PublishedArtifactPath::new(manifest.modules[0].module_summary_file.as_ref().unwrap())
            .unwrap();
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(manifest.modules.iter().flat_map(|entry| {
            std::iter::once(entry.artifact_file.clone())
                .chain(entry.module_summary_file.clone())
                .chain(entry.proof_witnesses.iter().map(|w| w.witness_path.clone()))
        }))
        .collect::<Vec<_>>();
    for case in 0..6 {
        let mut changed = manifest.clone();
        let mut summary = summaries[0].clone();
        let wrong = mizar_session::hash_text("caller-selected mismatch");
        match case {
            2 => changed.modules[0].module_summary_file = Some("summaries/missing.json".into()),
            3 => summary.module.module_path = "other_module".into(),
            4 => {
                changed.modules[0]
                    .module_summary_interface_hash
                    .as_mut()
                    .unwrap()
                    .digest = wrong
            }
            5 => summary.source_hash = wrong,
            _ => {}
        }
        summary.refresh_interface_hash().unwrap();
        let write = write_published_artifact(
            &root,
            &path,
            &module_summary_json(&summary).unwrap(),
            &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version),
            &[],
        )
        .unwrap();
        changed.modules[0]
            .module_summary_hash
            .as_mut()
            .unwrap()
            .digest = if case == 1 {
            wrong
        } else {
            write.artifact_hash
        };
        let published = write_manifest_file(&root, &changed).unwrap().artifact_hash;
        let hash = if case == 0 { wrong } else { published };
        let before = paths
            .iter()
            .map(|p| std::fs::read(root.join(p)).unwrap())
            .collect::<Vec<_>>();
        let original = read_published_artifacts(&root, hash).unwrap_err();
        match (case, &original) {
            (0 | 1, ManifestError::StoreIo(StoreIoError::ArtifactHashMismatch { .. })) => {}
            (
                2,
                ManifestError::StoreIo(StoreIoError::Io {
                    kind: std::io::ErrorKind::NotFound,
                    ..
                }),
            ) => {}
            (3, ManifestError::ModuleSummary { error, .. }) => assert!(matches!(
                error.as_ref(),
                ModuleSummaryError::ModuleIdentityMismatch { .. }
            )),
            (4, ManifestError::ModuleSummary { error, .. }) => assert!(matches!(
                error.as_ref(),
                ModuleSummaryError::ExpectedInterfaceHashMismatch { .. }
            )),
            (5, ManifestError::ReferencedArtifactMismatch { field, .. }) => {
                assert_eq!(field, "source_hash")
            }
            _ => panic!("unexpected delegated refusal for case {case}: {original:?}"),
        }
        assert_eq!(
            read_published_module_summary_index(&root, hash).unwrap_err(),
            original
        );
        assert_eq!(
            paths
                .iter()
                .map(|p| std::fs::read(root.join(p)).unwrap())
                .collect::<Vec<_>>(),
            before
        );
        assert!(!root.join("summaries/missing.json").exists());
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_label_export_candidates_exact_records_all_owners_identity_and_purity() {
    use mizar_artifact::{manifest::*, module_summary::*, store::*, verified_artifact::*};
    use mizar_doc::{
        artifact_reader::read_published_artifacts,
        doc_build::read_published_label_export_candidates as read,
    };
    let (root, mut manifest, mut summaries) = doc_module_summaries_fixture();
    let selected = read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap();
    let mut artifacts = read_published_artifacts(&root, selected.artifact_hash)
        .unwrap()
        .1;
    let mut unique = artifacts[0].exports[0].clone();
    unique.fully_qualified_name = "caller::unique".into();
    let mut last = unique.clone();
    last.origin_id = "z-owner".into();
    last.fully_qualified_name = "caller::multiple".into();
    last.namespace_path = vec!["uninterpreted".into()];
    last.visibility = ExportVisibility::Reexported;
    last.export_kind = "different-kind".into();
    last.source_range = SourceRangeSummary {
        start_byte: 20,
        end_byte: 30,
    };
    last.rendered_signature = "uninterpreted signature".into();
    last.interface_fingerprint.digest = mizar_session::hash_text("different interface");
    last.proof_status = None;
    last.documentation_ref = None;
    let mut first = last.clone();
    first.origin_id = "a-owner".into();
    first.proof_status = unique.proof_status;
    first.documentation_ref = unique.documentation_ref.clone();
    let mut unrelated = unique.clone();
    unrelated.origin_id = "unrelated".into();
    unrelated.fully_qualified_name = "caller::multiple_extra".into();
    artifacts[0].exports = vec![last.clone(), unique.clone(), unrelated, first.clone()];
    let mut foreign = unique.clone();
    foreign.origin_id = "foreign-owner".into();
    artifacts[1].exports = vec![foreign.clone()];
    summaries[0].exported_labels[0].owner_fully_qualified_name =
        unique.fully_qualified_name.clone();
    summaries[0].exported_labels[1].owner_fully_qualified_name = first.fully_qualified_name.clone();
    let mut unmatched = summaries[0].exported_labels[0].clone();
    unmatched.origin_id = "unmatched-label".into();
    unmatched.owner_fully_qualified_name = "caller::unmatched".into();
    summaries[0].exported_labels.push(unmatched);
    summaries[1].exported_labels = summaries[0].exported_labels.clone();
    for (index, ((entry, artifact), summary)) in manifest
        .modules
        .iter_mut()
        .zip(&mut artifacts)
        .zip(&mut summaries)
        .enumerate()
    {
        artifact.module.module_path = "same_path".into();
        artifact.module.package_version = Some(format!("1.{index}"));
        summary.module = artifact.module.clone();
        entry.module = artifact.module.clone();
        artifact.refresh_hashes().unwrap();
        let json = if index == 0 {
            verified_artifact_json(artifact)
        } else {
            builtin_verified_artifact_json(artifact)
        }
        .unwrap();
        let write = write_published_artifact(
            &root,
            &PublishedArtifactPath::new(&entry.artifact_file).unwrap(),
            &json,
            &artifact_hash_domain(VERIFIED_ARTIFACT_SCHEMA_FAMILY, artifact.schema_version),
            &artifact_hash_excluded_paths(),
        )
        .unwrap();
        entry.artifact_hash.digest = write.artifact_hash;
        entry.interface_hash.digest = artifact.interface_hash;
        entry.implementation_hash.digest = artifact.implementation_hash;
        summary.refresh_interface_hash().unwrap();
        let write = write_published_artifact(
            &root,
            &PublishedArtifactPath::new(entry.module_summary_file.as_ref().unwrap()).unwrap(),
            &module_summary_json(summary).unwrap(),
            &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version),
            &[],
        )
        .unwrap();
        entry.module_summary_hash.as_mut().unwrap().digest = write.artifact_hash;
        entry.module_summary_interface_hash.as_mut().unwrap().digest = summary.interface_hash;
    }
    let hash = write_manifest_file(&root, &manifest).unwrap().artifact_hash;
    let selected = read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap();
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(manifest.modules.iter().flat_map(|entry| {
            std::iter::once(entry.artifact_file.clone())
                .chain(entry.module_summary_file.clone())
                .chain(entry.proof_witnesses.iter().map(|w| w.witness_path.clone()))
        }))
        .collect::<Vec<_>>();
    let before = paths
        .iter()
        .map(|p| std::fs::read(root.join(p)).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        summaries[0].module.module_path,
        summaries[1].module.module_path
    );
    assert_ne!(summaries[0].module, summaries[1].module);
    assert!(
        summaries[0]
            .exported_labels
            .iter()
            .all(|label| label.label == "same-label")
    );
    for _ in 0..2 {
        for (module, label, expected) in [
            (
                &summaries[0].module,
                &summaries[0].exported_labels[0],
                vec![unique.clone()],
            ),
            (
                &summaries[0].module,
                &summaries[0].exported_labels[1],
                vec![first.clone(), last.clone()],
            ),
            (
                &summaries[0].module,
                &summaries[0].exported_labels[2],
                vec![],
            ),
            (
                &summaries[1].module,
                &summaries[1].exported_labels[0],
                vec![foreign.clone()],
            ),
            (
                &summaries[1].module,
                &summaries[1].exported_labels[1],
                vec![],
            ),
        ] {
            assert_eq!(
                read(&root, hash, module, label).unwrap(),
                (selected.clone(), Some(expected))
            );
        }
    }
    let cache = root.join(format!(
        ".library-index/doc-exports/{}.bin",
        manifest.modules[0].artifact_file
    ));
    let cold_bytes =
        std::fs::read(&cache).expect("published label route persists candidate positions");
    for damaged in [Some(&b"corrupt postings"[..]), None] {
        if let Some(bytes) = damaged {
            std::fs::write(&cache, bytes).unwrap();
        } else {
            std::fs::remove_file(&cache).unwrap();
        }
        assert_eq!(
            read(
                &root,
                hash,
                &summaries[0].module,
                &summaries[0].exported_labels[1]
            )
            .unwrap(),
            (selected.clone(), Some(vec![first.clone(), last.clone()]))
        );
        assert_eq!(std::fs::read(&cache).unwrap(), cold_bytes);
    }
    std::fs::remove_file(&cache).unwrap();
    std::fs::create_dir(&cache).unwrap();
    assert_eq!(
        read(
            &root,
            hash,
            &summaries[0].module,
            &summaries[0].exported_labels[1]
        )
        .unwrap(),
        (selected.clone(), Some(vec![first.clone(), last.clone()]))
    );
    for field in 0..6 {
        let mut forged = summaries[0].exported_labels[0].clone();
        match field {
            0 => forged.origin_id.push_str("-forged"),
            1 => forged.label.push_str("-forged"),
            2 => forged.owner_fully_qualified_name = first.fully_qualified_name.clone(),
            3 => forged.visibility = "private".into(),
            4 => forged.source_range.end_byte += 1,
            5 => forged.target_kind.push_str("-forged"),
            _ => unreachable!(),
        }
        assert_eq!(
            read(&root, hash, &summaries[0].module, &forged).unwrap(),
            (selected.clone(), None)
        );
    }
    assert_eq!(
        paths
            .iter()
            .map(|p| std::fs::read(root.join(p)).unwrap())
            .collect::<Vec<_>>(),
        before
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_label_export_candidates_absences_and_original_errors_before_lookup() {
    use mizar_artifact::{manifest::*, module_summary::*, store::*};
    use mizar_doc::doc_build::{
        read_published_export_index, read_published_label_export_candidates as read,
    };
    let (root, manifest, summaries) = doc_module_summaries_fixture();
    let label = &summaries[0].exported_labels[0];
    let module = &summaries[0].module;
    let mut missing = module.clone();
    missing.package_version = Some("missing-coordinate".into());
    let mut forged = label.clone();
    forged.origin_id.push_str("-forged");
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(manifest.modules.iter().flat_map(|entry| {
            std::iter::once(entry.artifact_file.clone())
                .chain(entry.module_summary_file.clone())
                .chain(entry.proof_witnesses.iter().map(|w| w.witness_path.clone()))
        }))
        .collect::<Vec<_>>();
    for case in 0..7 {
        let mut changed = manifest.clone();
        let mut summary = summaries[0].clone();
        let wrong = mizar_session::hash_text("caller-selected mismatch");
        match case {
            2 => summary.module.module_path = "other_module".into(),
            3 => summary.source_hash = wrong,
            4 => summary.exported_labels.clear(),
            5 => {
                changed.modules[0].module_summary_file = None;
                changed.modules[0].module_summary_hash = None;
                changed.modules[0].module_summary_interface_hash = None;
            }
            6 => changed.modules.clear(),
            _ => {}
        }
        summary.refresh_interface_hash().unwrap();
        let path =
            PublishedArtifactPath::new(manifest.modules[0].module_summary_file.as_ref().unwrap())
                .unwrap();
        let write = write_published_artifact(
            &root,
            &path,
            &module_summary_json(&summary).unwrap(),
            &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version),
            &[],
        )
        .unwrap();
        if case != 5 && case != 6 {
            changed.modules[0]
                .module_summary_hash
                .as_mut()
                .unwrap()
                .digest = write.artifact_hash;
            changed.modules[0]
                .module_summary_interface_hash
                .as_mut()
                .unwrap()
                .digest = summary.interface_hash;
        }
        let published = write_manifest_file(&root, &changed).unwrap().artifact_hash;
        let hash = if case == 1 { wrong } else { published };
        let before = paths
            .iter()
            .map(|p| std::fs::read(root.join(p)).unwrap())
            .collect::<Vec<_>>();
        if (1..=3).contains(&case) {
            let original = read_published_export_index(&root, hash).unwrap_err();
            match (case, &original) {
                (1, ManifestError::StoreIo(StoreIoError::ArtifactHashMismatch { .. })) => {}
                (2, ManifestError::ModuleSummary { error, .. }) => assert!(matches!(
                    error.as_ref(),
                    ModuleSummaryError::ModuleIdentityMismatch { .. }
                )),
                (3, ManifestError::ReferencedArtifactMismatch { field, .. }) => {
                    assert_eq!(field, "source_hash")
                }
                _ => panic!("unexpected original error for case {case}: {original:?}"),
            }
            for (module, label) in [(&missing, label), (module, &forged)] {
                assert_eq!(read(&root, hash, module, label).unwrap_err(), original);
            }
        } else {
            let selected = read_manifest_file(&root, ManifestFileReadOptions::default()).unwrap();
            assert_eq!(
                read(&root, hash, module, label).unwrap(),
                (
                    selected.clone(),
                    if case == 0 { Some(vec![]) } else { None }
                )
            );
            for (module, label) in [(&missing, label), (module, &forged)] {
                assert_eq!(
                    read(&root, hash, module, label).unwrap(),
                    (selected.clone(), None)
                );
            }
        }
        assert_eq!(
            paths
                .iter()
                .map(|p| std::fs::read(root.join(p)).unwrap())
                .collect::<Vec<_>>(),
            before
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}

fn doc_build_case_fixture(
    package_id: &str,
) -> (
    PathBuf,
    mizar_artifact::manifest::ArtifactManifest,
    Vec<mizar_artifact::verified_artifact::VerifiedArtifact>,
    mizar_session::Hash,
) {
    let (root, mut manifest, mut artifacts) = doc_published_fixture();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("src/source.miz"),
        ":: stored source path fixture\n",
    )
    .unwrap();
    manifest.package.package_id = package_id.into();
    manifest.package.package_version = Some("1.0.0-test".into());
    for artifact in &mut artifacts {
        artifact.module.package_id = package_id.into();
        artifact.module.package_version = Some("1.0.0-test".into());
        artifact.source_file = "src/source.miz".into();
    }
    let hash = doc_export_index_publish(&root, &mut manifest, &mut artifacts);
    (root, manifest, artifacts, hash)
}

fn doc_build_summary_fixture(
    package_id: &str,
    empty_summary: bool,
    duplicate_export: bool,
) -> (
    PathBuf,
    mizar_artifact::manifest::ArtifactManifest,
    Vec<mizar_artifact::verified_artifact::VerifiedArtifact>,
    Vec<mizar_artifact::module_summary::ModuleSummary>,
    mizar_session::Hash,
) {
    use mizar_artifact::{
        manifest::*,
        module_summary::*,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::*,
    };
    let (root, mut manifest, mut summaries) = doc_module_summaries_fixture();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("src/source.miz"),
        ":: stored source path fixture\n",
    )
    .unwrap();
    let old_hash = read_manifest_file(&root, Default::default())
        .unwrap()
        .artifact_hash;
    let (_, mut artifacts) =
        mizar_doc::artifact_reader::read_published_artifacts(&root, old_hash).unwrap();
    manifest.package.package_id = package_id.into();
    manifest.package.package_version = Some("1.0.0-test".into());
    for (artifact, summary) in artifacts.iter_mut().zip(&mut summaries) {
        artifact.module.package_id = package_id.into();
        artifact.module.package_version = Some("1.0.0-test".into());
        summary.module = artifact.module.clone();
        summary.source_hash = artifact.source_hash;
        if empty_summary {
            summary.exported_symbols.clear();
            summary.exported_labels.clear();
            summary.lexical_summary.contributions.clear();
            summary.reexports.clear();
            summary.dependency_interfaces.clear();
        } else if let Some(label) = summary.exported_labels.first_mut() {
            label.owner_fully_qualified_name = artifact.exports[0].fully_qualified_name.clone();
        }
        if duplicate_export {
            let mut duplicate = artifact.exports[0].clone();
            duplicate.origin_id.push_str("-second");
            artifact.exports.push(duplicate);
        }
        summary.refresh_interface_hash().unwrap();
        *summary = read_module_summary(&module_summary_json(summary).unwrap(), Default::default())
            .unwrap();
    }
    doc_export_index_publish(&root, &mut manifest, &mut artifacts);
    for (index, (entry, summary)) in manifest.modules.iter_mut().zip(&summaries).enumerate() {
        let path = PublishedArtifactPath::new(format!("summaries/doc_build_{index}.json")).unwrap();
        let write = write_published_artifact(
            &root,
            &path,
            &module_summary_json(summary).unwrap(),
            &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version),
            &[],
        )
        .unwrap();
        entry.module_summary_file = Some(path.as_str().into());
        entry.module_summary_hash = Some(ArtifactHashRef::new(
            ArtifactHashClass::Artifact,
            MODULE_SUMMARY_SCHEMA_FAMILY,
            summary.schema_version,
            write.artifact_hash,
        ));
        entry.module_summary_interface_hash = Some(ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            MODULE_SUMMARY_SCHEMA_FAMILY,
            summary.schema_version,
            summary.interface_hash,
        ));
    }
    let hash = write_manifest_file(&root, &manifest).unwrap().artifact_hash;
    (root, manifest, artifacts, summaries, hash)
}

fn doc_build_registry(
    publications: &[(
        &Path,
        &mizar_artifact::manifest::ArtifactManifest,
        &[mizar_artifact::verified_artifact::VerifiedArtifact],
    )],
) -> (
    mizar_session::SnapshotRegistry,
    mizar_session::BuildRequestId,
    mizar_session::BuildSnapshot,
    mizar_session::WorkspaceRoot,
) {
    use mizar_session::{
        BuildRequestId, DependencyArtifactRef, Edition, InMemorySessionIdAllocator, ModulePath,
        PackageId, SnapshotInput, SourceOrigin, SourceVersion, ToolchainInfo, WorkspaceRoot,
    };
    let ids = InMemorySessionIdAllocator::new();
    let registry = mizar_session::SnapshotRegistry::new();
    let request: BuildRequestId = ids.next_request_id().unwrap();
    let workspace = WorkspaceRoot::new("doc-build-workspace");
    let first_manifest = &publications[0].1;
    let initial_input = SnapshotInput {
        workspace_root: workspace.clone(),
        source_versions: Vec::new(),
        dependency_artifacts: Vec::<DependencyArtifactRef>::new(),
        lockfile_hash: first_manifest.lockfile_hash.digest,
        toolchain: ToolchainInfo::new(first_manifest.toolchain.clone()),
        verifier_config_hash: first_manifest.verifier_config_hash.digest,
    };
    let (initial, _) = registry
        .create_snapshot(request, initial_input.clone())
        .unwrap();
    let mut sources = Vec::new();
    for (root, manifest, artifacts) in publications {
        for (entry, artifact) in manifest.modules.iter().zip(*artifacts) {
            sources.push(SourceVersion {
                source_id: ids.next_source_id(initial.id).unwrap(),
                package_id: PackageId::new(artifact.module.package_id.clone()),
                module_path: ModulePath::new(artifact.module.module_path.clone()),
                normalized_path: mizar_session::normalize_path(
                    root,
                    &root.join(&entry.source_file),
                )
                .unwrap(),
                source_hash: entry.source_hash,
                edition: Edition::new(artifact.module.language_edition.clone()),
                origin: SourceOrigin::Disk,
            });
        }
    }
    let input = SnapshotInput {
        workspace_root: workspace.clone(),
        source_versions: sources,
        dependency_artifacts: Vec::<DependencyArtifactRef>::new(),
        lockfile_hash: first_manifest.lockfile_hash.digest,
        toolchain: ToolchainInfo::new(first_manifest.toolchain.clone()),
        verifier_config_hash: first_manifest.verifier_config_hash.digest,
    };
    let (snapshot, _) = registry.create_snapshot(request, input).unwrap();
    (registry, request, snapshot, workspace)
}

#[test]
fn doc_build_switches_preserve_independent_policies_and_publication_bytes() {
    use mizar_doc::doc_build::*;
    let (root, manifest, artifacts, hash) = doc_build_case_fixture("doc-switches");
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(
            manifest
                .modules
                .iter()
                .map(|entry| entry.artifact_file.clone()),
        )
        .collect::<Vec<_>>();
    let before = paths
        .iter()
        .map(|path| std::fs::read(root.join(path)).unwrap())
        .collect::<Vec<_>>();
    let publications = [(root.as_path(), &manifest, artifacts.as_slice())];
    let (registry, build_request, snapshot, workspace) = doc_build_registry(&publications);
    let selected = DocPublicationRequest {
        package: manifest.package.clone(),
        artifact_root: root.clone(),
        expected_manifest_hash: hash,
        output_dir: root.join("output"),
        source_bundle: None,
        dependency_indexes: None,
        import_order: BTreeMap::new(),
    };
    let mut plans = Vec::new();
    for flags in [
        [false, false, false, false, false],
        [true, false, false, false, false],
        [true, true, false, false, false],
        [true, false, true, false, false],
        [true, false, false, true, false],
        [true, false, false, false, true],
        [false, true, true, true, true],
    ] {
        let profile = Phase16Profile {
            render_docs: flags[0],
            extract_code: flags[1],
            fail_on_doc_warnings: flags[2],
            fail_on_extraction_warnings: flags[3],
            include_private_docs: flags[4],
        };
        let selected = if profile.render_docs {
            selected.clone()
        } else {
            DocPublicationRequest {
                artifact_root: root.join("missing-publication"),
                expected_manifest_hash: mizar_session::hash_text("missing"),
                ..selected.clone()
            }
        };
        let request = DocBuildRequest {
            profile: profile.clone(),
            publications: vec![selected],
        };
        let result = build_doc_plans(&registry, build_request, snapshot.id, &workspace, &request);
        if profile.render_docs {
            let plan = result.unwrap().pop().unwrap();
            assert_eq!(plan.profile, profile);
            plans.push(plan);
        } else {
            assert!(result.unwrap().is_empty());
        }
    }
    for plan in &plans[1..] {
        assert_eq!(plans[0].request, plan.request);
        assert_eq!(plans[0].index, plan.index);
        assert_eq!(plans[0].manifest, plan.manifest);
    }
    assert_eq!(
        std::iter::once("artifact-manifest.json".to_owned())
            .chain(
                manifest
                    .modules
                    .iter()
                    .map(|entry| entry.artifact_file.clone())
            )
            .map(|path| std::fs::read(root.join(path)).unwrap())
            .collect::<Vec<_>>(),
        before
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_build_keeps_package_module_and_empty_module_identities() {
    use mizar_artifact::manifest::PackageIdentity;
    use mizar_doc::doc_build::*;
    let (left_root, mut left_manifest, mut left_artifacts, _) = doc_build_case_fixture("doc-left");
    let (right_root, right_manifest, right_artifacts, right_summaries, right_hash) =
        doc_build_summary_fixture("doc-right", false, false);
    left_artifacts[0].exports.clear();
    let left_hash = doc_export_index_publish(&left_root, &mut left_manifest, &mut left_artifacts);
    let publications = [
        (
            left_root.as_path(),
            &left_manifest,
            left_artifacts.as_slice(),
        ),
        (
            right_root.as_path(),
            &right_manifest,
            right_artifacts.as_slice(),
        ),
    ];
    let (registry, build_request, snapshot, workspace) = doc_build_registry(&publications);
    let dependency = DependencyDocIndexRef {
        package: right_manifest.package.clone(),
        publication_hash: right_hash,
        path: right_root.join("dependency-index.json"),
    };
    let selected =
        |package: PackageIdentity, root: &Path, hash, dependency_indexes| DocPublicationRequest {
            package,
            artifact_root: root.into(),
            expected_manifest_hash: hash,
            output_dir: root.join("out"),
            source_bundle: Some(root.join("unavailable-source-bundle")),
            dependency_indexes,
            import_order: BTreeMap::new(),
        };
    let request = DocBuildRequest {
        profile: Phase16Profile {
            render_docs: true,
            extract_code: true,
            fail_on_doc_warnings: false,
            fail_on_extraction_warnings: false,
            include_private_docs: true,
        },
        publications: vec![
            selected(
                left_manifest.package.clone(),
                &left_root,
                left_hash,
                Some(vec![dependency.clone()]),
            ),
            selected(
                right_manifest.package.clone(),
                &right_root,
                right_hash,
                None,
            ),
        ],
    };
    let plans =
        build_doc_plans(&registry, build_request, snapshot.id, &workspace, &request).unwrap();
    assert_eq!(plans.len(), 2);
    for (plan, selected) in plans.iter().zip(&request.publications) {
        assert_eq!(&plan.request, selected);
        assert_eq!(plan.profile, request.profile);
        assert_eq!(plan.snapshot, snapshot.id);
        assert_eq!(plan.build_request, build_request);
        assert_eq!(
            plan.manifest,
            mizar_artifact::manifest::read_manifest_file(
                &selected.artifact_root,
                Default::default()
            )
            .unwrap()
        );
        assert_eq!(
            Some(&plan.index.package_version),
            plan.manifest.manifest.package.package_version.as_ref()
        );
    }
    for (plan, entries, source_artifacts) in [
        (&plans[0], &left_manifest.modules, &left_artifacts),
        (&plans[1], &right_manifest.modules, &right_artifacts),
    ] {
        assert_eq!(plan.index.modules.len(), 2);
        assert!(
            plan.index
                .modules
                .keys()
                .all(|identity| identity.package_id == plan.request.package.package_id)
        );
        let module_paths = plan
            .index
            .modules
            .keys()
            .map(|identity| identity.module_path.as_str())
            .collect::<Vec<_>>();
        assert_eq!(module_paths, vec!["module_0", "module_1"]);
        for entry in entries {
            let module = &plan.index.modules[&entry.module];
            assert_eq!(&module.artifact, entry);
            assert_eq!(
                module.summary.as_ref(),
                right_summaries
                    .iter()
                    .find(|summary| summary.module == entry.module)
            );
            let mut expected = source_artifacts
                .iter()
                .find(|artifact| artifact.module == entry.module)
                .unwrap()
                .exports
                .clone();
            expected.sort_by(|a, b| {
                a.fully_qualified_name
                    .cmp(&b.fully_qualified_name)
                    .then_with(|| a.origin_id.cmp(&b.origin_id))
            });
            assert_eq!(module.exports, expected);
        }
    }
    assert!(
        plans[0]
            .index
            .modules
            .values()
            .any(|module| module.exports.is_empty())
    );
    std::fs::remove_dir_all(left_root).unwrap();
    std::fs::remove_dir_all(right_root).unwrap();
}

#[test]
fn doc_build_canonicalizes_enumeration_and_preserves_import_order() {
    use mizar_doc::doc_build::*;
    let (one_root, one_manifest, one_artifacts, one_hash) = doc_build_case_fixture("doc-order");
    let (two_root, mut two_manifest, mut two_artifacts, _) = doc_build_case_fixture("doc-order");
    two_manifest.package.package_version = Some("2.0.0-test".into());
    for artifact in &mut two_artifacts {
        artifact.module.package_version = Some("2.0.0-test".into());
    }
    doc_export_index_publish(&two_root, &mut two_manifest, &mut two_artifacts);
    two_manifest.modules.reverse();
    two_artifacts.reverse();
    let two_hash = mizar_artifact::manifest::write_manifest_file(&two_root, &two_manifest)
        .unwrap()
        .artifact_hash;
    let publications = [(one_root.as_path(), &one_manifest, one_artifacts.as_slice())];
    let (registry, build_request, snapshot, workspace) = doc_build_registry(&publications);
    let module_ids = one_manifest
        .modules
        .iter()
        .map(|entry| entry.module.clone())
        .collect::<Vec<_>>();
    let imports = vec![module_ids[1].clone(), module_ids[0].clone()];
    let dependency = |package: &mizar_artifact::manifest::ArtifactManifest, hash, root: &Path| {
        DependencyDocIndexRef {
            package: package.package.clone(),
            publication_hash: hash,
            path: root.join("dep.json"),
        }
    };
    let mut dependencies = vec![
        dependency(&one_manifest, one_hash, &one_root),
        dependency(&two_manifest, two_hash, &two_root),
    ];
    let mut other_path = dependencies[0].clone();
    other_path.path = one_root.join("another-index.json");
    dependencies.push(other_path);
    let mut other_publication = dependencies[0].clone();
    other_publication.publication_hash = mizar_session::Hash::from_bytes([0; 32]);
    other_publication.path = one_root.join("zz-index.json");
    dependencies.push(other_publication.clone());
    let mut other_lock = other_publication.clone();
    other_lock.package.lockfile_identity = Some("opaque-lock".into());
    dependencies.push(other_lock.clone());
    let selected = |manifest: &mizar_artifact::manifest::ArtifactManifest,
                    hash,
                    root: &Path,
                    deps| DocPublicationRequest {
        package: manifest.package.clone(),
        artifact_root: root.into(),
        expected_manifest_hash: hash,
        output_dir: root.join("out"),
        source_bundle: None,
        dependency_indexes: Some(deps),
        import_order: BTreeMap::from([(module_ids[0].clone(), Some(imports.clone()))]),
    };
    let profile = Phase16Profile {
        render_docs: true,
        extract_code: true,
        fail_on_doc_warnings: true,
        fail_on_extraction_warnings: false,
        include_private_docs: false,
    };
    let forward = DocBuildRequest {
        profile: profile.clone(),
        publications: vec![
            selected(&one_manifest, one_hash, &one_root, dependencies.clone()),
            selected(&two_manifest, two_hash, &two_root, dependencies.clone()),
        ],
    };
    let mut reverse_deps = dependencies.clone();
    reverse_deps.reverse();
    let reverse = DocBuildRequest {
        profile,
        publications: vec![
            selected(&two_manifest, two_hash, &two_root, reverse_deps.clone()),
            selected(&one_manifest, one_hash, &one_root, reverse_deps),
        ],
    };
    let first =
        build_doc_plans(&registry, build_request, snapshot.id, &workspace, &forward).unwrap();
    let registry = std::sync::Arc::new(registry);
    let second = std::thread::spawn({
        let registry = std::sync::Arc::clone(&registry);
        let reverse = reverse.clone();
        let workspace = workspace.clone();
        move || {
            build_doc_plans(&registry, build_request, snapshot.id, &workspace, &reverse).unwrap()
        }
    })
    .join()
    .unwrap();
    assert_eq!(first, second);
    assert_eq!(second[0].index.package_version, "1.0.0-test");
    assert_eq!(second[1].index.package_version, "2.0.0-test");
    for plan in &second {
        assert_eq!(
            plan.request.import_order.get(&module_ids[0]),
            Some(&Some(imports.clone()))
        );
        let refs = plan.request.dependency_indexes.as_ref().unwrap();
        assert_eq!(refs[0], other_publication);
        assert_eq!(refs[1].path, one_root.join("another-index.json"));
        assert_eq!(refs[2].path, one_root.join("dep.json"));
        assert_eq!(refs[3], other_lock);
        assert_eq!(refs[4].package, two_manifest.package);
        let module_paths = plan
            .index
            .modules
            .keys()
            .map(|identity| identity.module_path.as_str())
            .collect::<Vec<_>>();
        assert_eq!(module_paths, vec!["module_0", "module_1"]);
    }
    std::fs::remove_dir_all(one_root).unwrap();
    std::fs::remove_dir_all(two_root).unwrap();
}

#[test]
fn doc_build_refuses_missing_required_metadata_without_defaults() {
    use mizar_artifact::{manifest::*, store::*, verified_artifact::*};
    use mizar_doc::doc_build::*;
    for case in 0..4 {
        let (root, mut manifest, mut artifacts, _) = doc_build_case_fixture("doc-required");
        let source_publications = [(root.as_path(), &manifest, artifacts.as_slice())];
        let (registry, build_request, snapshot, workspace) =
            doc_build_registry(&source_publications);
        match case {
            0 => manifest.package.package_version = None,
            1 => {
                artifacts[0].module.package_version = None;
                doc_export_index_publish(&root, &mut manifest, &mut artifacts);
            }
            _ => {
                let entry = &mut manifest.modules[0];
                let path = PublishedArtifactPath::new(&entry.artifact_file).unwrap();
                let mut json = parse_artifact_bytes(
                    &std::fs::read(root.join(path.as_str())).unwrap(),
                    path.as_str(),
                )
                .unwrap();
                let CanonicalJson::Object(fields) = &mut json else {
                    unreachable!()
                };
                if case == 2 {
                    fields.remove("source_file");
                } else {
                    let CanonicalJson::Array(exports) = fields.get_mut("exports").unwrap() else {
                        unreachable!()
                    };
                    let CanonicalJson::Object(export) = &mut exports[0] else {
                        unreachable!()
                    };
                    export.remove("source_range");
                }
                entry.artifact_hash.digest = write_published_artifact(
                    &root,
                    &path,
                    &json,
                    &artifact_hash_domain(
                        VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                        entry.artifact_hash.schema_version,
                    ),
                    &artifact_hash_excluded_paths(),
                )
                .unwrap()
                .artifact_hash;
            }
        }
        let hash = write_manifest_file(&root, &manifest).unwrap().artifact_hash;
        let package = manifest.package.clone();
        let request = DocBuildRequest {
            profile: Phase16Profile {
                render_docs: true,
                extract_code: false,
                fail_on_doc_warnings: false,
                fail_on_extraction_warnings: false,
                include_private_docs: false,
            },
            publications: vec![DocPublicationRequest {
                package,
                artifact_root: root.clone(),
                expected_manifest_hash: hash,
                output_dir: root.join("output"),
                source_bundle: None,
                dependency_indexes: None,
                import_order: BTreeMap::new(),
            }],
        };
        assert!(
            build_doc_plans(&registry, build_request, snapshot.id, &workspace, &request).is_err(),
            "case {case}"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    let (plain_root, plain_manifest, plain_artifacts, plain_hash) =
        doc_build_case_fixture("doc-summary-states");
    let (empty_root, empty_manifest, empty_artifacts, _, empty_hash) =
        doc_build_summary_fixture("doc-summary-states", true, false);
    for (root, manifest, hash) in [
        (&plain_root, &plain_manifest, plain_hash),
        (&empty_root, &empty_manifest, empty_hash),
    ] {
        let publications = [(
            root.as_path(),
            manifest,
            if root == &plain_root {
                plain_artifacts.as_slice()
            } else {
                empty_artifacts.as_slice()
            },
        )];
        let (registry, build_request, snapshot, workspace) = doc_build_registry(&publications);
        let request = DocBuildRequest {
            profile: Phase16Profile {
                render_docs: true,
                extract_code: false,
                fail_on_doc_warnings: false,
                fail_on_extraction_warnings: false,
                include_private_docs: false,
            },
            publications: vec![DocPublicationRequest {
                package: manifest.package.clone(),
                artifact_root: root.clone(),
                expected_manifest_hash: hash,
                output_dir: root.join("out"),
                source_bundle: None,
                dependency_indexes: None,
                import_order: BTreeMap::new(),
            }],
        };
        let plan = build_doc_plans(&registry, build_request, snapshot.id, &workspace, &request)
            .unwrap()
            .remove(0);
        if root == &plain_root {
            assert!(
                plan.index
                    .modules
                    .values()
                    .all(|module| module.summary.is_none())
            );
        } else {
            assert!(plan.index.modules.values().all(|module| {
                module
                    .summary
                    .as_ref()
                    .is_some_and(|summary| summary.exported_labels.is_empty())
            }));
        }
    }
    std::fs::remove_dir_all(plain_root).unwrap();
    std::fs::remove_dir_all(empty_root).unwrap();
}

#[test]
fn doc_build_refuses_tampering_mismatches_and_partial_plans() {
    use mizar_artifact::manifest::*;
    use mizar_doc::doc_build::*;
    let (root, manifest, artifacts, hash) = doc_build_case_fixture("doc-refusal");
    let publications = [(root.as_path(), &manifest, artifacts.as_slice())];
    let (registry, build_request, snapshot, workspace) = doc_build_registry(&publications);
    let selected = DocPublicationRequest {
        package: manifest.package.clone(),
        artifact_root: root.clone(),
        expected_manifest_hash: hash,
        output_dir: root.join("out"),
        source_bundle: None,
        dependency_indexes: None,
        import_order: BTreeMap::new(),
    };
    let request = |publications| DocBuildRequest {
        profile: Phase16Profile {
            render_docs: true,
            extract_code: false,
            fail_on_doc_warnings: false,
            fail_on_extraction_warnings: false,
            include_private_docs: false,
        },
        publications,
    };
    assert!(matches!(
        build_doc_plans(
            &registry,
            build_request,
            snapshot.id,
            &workspace,
            &request(vec![DocPublicationRequest {
                expected_manifest_hash: mizar_session::hash_text("wrong"),
                ..selected.clone()
            }])
        ),
        Err(DocBuildError::Publication(_))
    ));
    assert!(matches!(
        build_doc_plans(
            &registry,
            build_request,
            snapshot.id,
            &mizar_session::WorkspaceRoot::new("other-workspace"),
            &request(vec![selected.clone()])
        ),
        Err(DocBuildError::Binding(_))
    ));
    assert!(matches!(
        build_doc_plans(
            &registry,
            build_request,
            snapshot.id,
            &workspace,
            &request(vec![DocPublicationRequest {
                package: PackageIdentity {
                    package_id: "wrong-package".into(),
                    ..manifest.package.clone()
                },
                ..selected.clone()
            }])
        ),
        Err(DocBuildError::Binding(_))
    ));
    let (bad_root, mut bad_manifest, mut bad_artifacts, _) = doc_build_case_fixture("doc-refusal");
    bad_artifacts[0].source_hash = mizar_session::hash_text("different source");
    bad_artifacts[0].refresh_hashes().unwrap();
    doc_export_index_publish(&bad_root, &mut bad_manifest, &mut bad_artifacts);
    bad_manifest.modules[0].source_hash = bad_artifacts[0].source_hash;
    let bad_hash = write_manifest_file(&bad_root, &bad_manifest)
        .unwrap()
        .artifact_hash;
    let bad = DocPublicationRequest {
        package: bad_manifest.package.clone(),
        artifact_root: bad_root.clone(),
        expected_manifest_hash: bad_hash,
        output_dir: bad_root.join("out"),
        source_bundle: None,
        dependency_indexes: None,
        import_order: BTreeMap::new(),
    };
    assert!(matches!(
        build_doc_plans(
            &registry,
            build_request,
            snapshot.id,
            &workspace,
            &request(vec![selected.clone(), bad])
        ),
        Err(DocBuildError::Binding(_))
    ));

    let (provenance_root, mut provenance_manifest, provenance_artifacts, _) =
        doc_build_case_fixture("doc-refusal");
    provenance_manifest.toolchain = "different-toolchain".into();
    let provenance_hash = write_manifest_file(&provenance_root, &provenance_manifest)
        .unwrap()
        .artifact_hash;
    let provenance = DocPublicationRequest {
        package: provenance_manifest.package.clone(),
        artifact_root: provenance_root.clone(),
        expected_manifest_hash: provenance_hash,
        output_dir: provenance_root.join("out"),
        source_bundle: None,
        dependency_indexes: None,
        import_order: BTreeMap::new(),
    };
    let provenance_publications = [(
        provenance_root.as_path(),
        &provenance_manifest,
        provenance_artifacts.as_slice(),
    )];
    let (provenance_registry, provenance_request, provenance_snapshot, provenance_workspace) =
        doc_build_registry(&provenance_publications);
    assert!(matches!(
        build_doc_plans(
            &provenance_registry,
            provenance_request,
            provenance_snapshot.id,
            &provenance_workspace,
            &request(vec![provenance])
        ),
        Err(DocBuildError::Binding(_))
    ));

    let stale_input = mizar_session::SnapshotInput {
        workspace_root: workspace.clone(),
        source_versions: snapshot.source_versions.clone(),
        dependency_artifacts: snapshot.dependency_artifacts.clone(),
        lockfile_hash: snapshot.lockfile_hash,
        toolchain: snapshot.toolchain.clone(),
        verifier_config_hash: mizar_session::hash_text("changed config"),
    };
    registry
        .create_snapshot(build_request, stale_input)
        .unwrap();
    assert!(matches!(
        build_doc_plans(
            &registry,
            build_request,
            snapshot.id,
            &workspace,
            &request(vec![selected.clone()])
        ),
        Err(DocBuildError::Binding(_))
    ));

    let (empty_root, mut empty_manifest, _, _) = doc_build_case_fixture("doc-empty-package");
    empty_manifest.modules.clear();
    let empty_hash = write_manifest_file(&empty_root, &empty_manifest)
        .unwrap()
        .artifact_hash;
    let no_sources = doc_build_registry(&[(empty_root.as_path(), &empty_manifest, &[])]);
    let empty_request = DocBuildRequest {
        profile: Phase16Profile {
            render_docs: true,
            extract_code: false,
            fail_on_doc_warnings: false,
            fail_on_extraction_warnings: false,
            include_private_docs: false,
        },
        publications: vec![DocPublicationRequest {
            package: empty_manifest.package.clone(),
            artifact_root: empty_root.clone(),
            expected_manifest_hash: empty_hash,
            output_dir: empty_root.join("out"),
            source_bundle: None,
            dependency_indexes: None,
            import_order: BTreeMap::new(),
        }],
    };
    assert!(matches!(
        build_doc_plans(
            &no_sources.0,
            no_sources.1,
            no_sources.2.id,
            &no_sources.3,
            &empty_request
        ),
        Err(DocBuildError::Binding(_))
    ));
    std::fs::remove_dir_all(empty_root).unwrap();
    std::fs::remove_dir_all(bad_root).unwrap();
    std::fs::remove_dir_all(provenance_root).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_build_label_candidates_keep_absence_and_all_exact_matches() {
    use mizar_doc::doc_build::*;
    let (root, manifest, artifacts, summaries, hash) =
        doc_build_summary_fixture("doc-labels", false, true);
    let publications = [(root.as_path(), &manifest, artifacts.as_slice())];
    let (registry, build_request, snapshot, workspace) = doc_build_registry(&publications);
    let module = &manifest.modules[0].module;
    let import_order = BTreeMap::from([
        (manifest.modules[0].module.clone(), None),
        (manifest.modules[1].module.clone(), Some(Vec::new())),
    ]);
    let request = DocBuildRequest {
        profile: Phase16Profile {
            render_docs: true,
            extract_code: false,
            fail_on_doc_warnings: false,
            fail_on_extraction_warnings: false,
            include_private_docs: false,
        },
        publications: vec![DocPublicationRequest {
            package: manifest.package.clone(),
            artifact_root: root.clone(),
            expected_manifest_hash: hash,
            output_dir: root.join("out"),
            source_bundle: None,
            dependency_indexes: None,
            import_order: import_order.clone(),
        }],
    };
    let plan = build_doc_plans(&registry, build_request, snapshot.id, &workspace, &request)
        .unwrap()
        .remove(0);
    assert_eq!(plan.request.dependency_indexes, None);
    assert_eq!(plan.request.import_order, import_order);
    assert_eq!(plan.manifest.manifest.modules, manifest.modules);
    for (entry, original_summary) in manifest.modules.iter().zip(&summaries) {
        let retained = &plan.index.modules[&entry.module];
        assert_eq!(&retained.artifact, entry);
        assert_eq!(retained.summary.as_ref(), Some(original_summary));
    }
    let summary = plan.index.modules[module].summary.as_ref().unwrap();
    let label = summaries[0]
        .exported_labels
        .iter()
        .find(|label| {
            label.owner_fully_qualified_name == artifacts[0].exports[0].fully_qualified_name
        })
        .unwrap();
    let mut expected_candidates = artifacts[0]
        .exports
        .iter()
        .filter(|export| export.fully_qualified_name == label.owner_fully_qualified_name)
        .collect::<Vec<_>>();
    expected_candidates.sort_by(|a, b| {
        a.fully_qualified_name
            .cmp(&b.fully_qualified_name)
            .then_with(|| a.origin_id.cmp(&b.origin_id))
    });
    assert_eq!(
        plan.index.label_export_candidates(module, label),
        Some(expected_candidates)
    );
    let mut forged = label.clone();
    forged.origin_id.push_str("-forged");
    assert_eq!(plan.index.label_export_candidates(module, &forged), None);
    let zero = summaries[0]
        .exported_labels
        .iter()
        .find(|candidate| *candidate != label)
        .unwrap();
    assert_eq!(
        plan.index.label_export_candidates(module, zero),
        Some(Vec::new())
    );
    let mut absent_module = module.clone();
    absent_module.module_path = "absent-module".into();
    assert_eq!(
        plan.index.label_export_candidates(&absent_module, label),
        None
    );
    assert_eq!(summary.exported_labels, summaries[0].exported_labels);
    assert!(
        plan.index
            .modules
            .values()
            .all(|module| module.summary.is_some())
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_native_lexical_literal_trivia_and_annotation_strings() {
    use mizar_doc::artifact_reader::read_native_lexical_source;
    use mizar_lexer::{
        CommentKind::*, CommentTrivia, PreprocessedLexicalSource, SourcePreprocessMap,
        SourcePreprocessMapSegment::*, SourceSpan as Span,
    };
    let (root, manifest, _) = doc_published_fixture();
    let publication_paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(manifest.modules.iter().map(|m| m.artifact_file.clone()))
        .chain(
            manifest.modules[1]
                .proof_witnesses
                .iter()
                .map(|w| w.witness_path.clone()),
        )
        .collect::<Vec<_>>();
    let before = publication_paths
        .iter()
        .map(|p| std::fs::read(root.join(p)).unwrap())
        .collect::<Vec<_>>();
    let text = "::: λ\n:: n\nx::=b=::y\n@latex(\":::λ\", '::=x=::')\n";
    let path = root.join("src/source.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    assert_eq!(
        read_native_lexical_source(&root, "src/source.miz", mizar_session::hash_text(text))
            .unwrap(),
        Some((
            text.to_owned(),
            None,
            PreprocessedLexicalSource {
                lexical_text: "\n\nx y\n@latex(\":::λ\", '::=x=::')\n".into(),
                comments: vec![
                    CommentTrivia {
                        kind: Documentation,
                        lexeme: "::: λ\n".into(),
                        span: Span::new(0, 7)
                    },
                    CommentTrivia {
                        kind: SingleLine,
                        lexeme: ":: n\n".into(),
                        span: Span::new(7, 12)
                    },
                    CommentTrivia {
                        kind: MultiLine,
                        lexeme: "::=b=::".into(),
                        span: Span::new(13, 20)
                    },
                ],
                diagnostics: vec![],
                preprocess_map: SourcePreprocessMap {
                    segments: vec![
                        RemovedComment {
                            source: Span::new(0, 7),
                            kind: Documentation
                        },
                        SyntheticWhitespace {
                            lexical: Span::new(0, 1),
                            anchor: Span::new(6, 7)
                        },
                        RemovedComment {
                            source: Span::new(7, 12),
                            kind: SingleLine
                        },
                        SyntheticWhitespace {
                            lexical: Span::new(1, 2),
                            anchor: Span::new(11, 12)
                        },
                        Original {
                            lexical: Span::new(2, 3),
                            source: Span::new(12, 13)
                        },
                        RemovedComment {
                            source: Span::new(13, 20),
                            kind: MultiLine
                        },
                        SyntheticWhitespace {
                            lexical: Span::new(3, 4),
                            anchor: Span::new(13, 20)
                        },
                        Original {
                            lexical: Span::new(4, 33),
                            source: Span::new(20, 49)
                        },
                    ]
                },
            }
        ))
    );
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    assert_eq!(
        publication_paths
            .iter()
            .map(|p| std::fs::read(root.join(p)).unwrap())
            .collect::<Vec<_>>(),
        before
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_native_lexical_normalized_unicode_and_both_map_frames() {
    use mizar_doc::artifact_reader::read_native_lexical_source;
    use mizar_lexer::{
        CommentKind::*, CommentTrivia, PreprocessedLexicalSource, SourcePreprocessDiagnostic,
        SourcePreprocessDiagnosticCode, SourcePreprocessDiagnosticPayload, SourcePreprocessMap,
        SourcePreprocessMapSegment::*, SourceSpan as Span,
    };
    use mizar_session::source_map::{LoadingMapSegment, TextRange};
    let (root, _, _) = doc_published_fixture();
    let raw = "\u{feff}\u{feff}::: λ\r\nx::=μ=::y\r\n";
    let normalized = "\u{feff}::: λ\nx::=μ=::y\n";
    let path = root.join("src/source.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, raw).unwrap();
    assert_eq!(
        read_native_lexical_source(&root, &path, mizar_session::hash_text(normalized)).unwrap(),
        Some((
            normalized.to_owned(),
            Some(vec![
                LoadingMapSegment::RemovedLeadingBom {
                    original: TextRange { start: 0, end: 3 }
                },
                LoadingMapSegment::Original {
                    loaded: TextRange { start: 0, end: 9 },
                    original: TextRange { start: 3, end: 12 }
                },
                LoadingMapSegment::NormalizedNewline {
                    loaded: TextRange { start: 9, end: 10 },
                    original: TextRange { start: 12, end: 14 }
                },
                LoadingMapSegment::Original {
                    loaded: TextRange { start: 10, end: 20 },
                    original: TextRange { start: 14, end: 24 }
                },
                LoadingMapSegment::NormalizedNewline {
                    loaded: TextRange { start: 20, end: 21 },
                    original: TextRange { start: 24, end: 26 }
                },
            ]),
            PreprocessedLexicalSource {
                lexical_text: "\u{feff}\nx y\n".into(),
                comments: vec![
                    CommentTrivia {
                        kind: Documentation,
                        lexeme: "::: λ\n".into(),
                        span: Span::new(3, 10)
                    },
                    CommentTrivia {
                        kind: MultiLine,
                        lexeme: "::=μ=::".into(),
                        span: Span::new(11, 19)
                    },
                ],
                diagnostics: vec![SourcePreprocessDiagnostic {
                    code: SourcePreprocessDiagnosticCode::NonAsciiCode,
                    message: "code regions must be ASCII before lexing".into(),
                    span: Span::new(0, 3),
                    payload: SourcePreprocessDiagnosticPayload::NonAsciiCode {
                        character: '\u{feff}',
                        utf8_len: 3,
                    },
                }],
                preprocess_map: SourcePreprocessMap {
                    segments: vec![
                        Original {
                            lexical: Span::new(0, 3),
                            source: Span::new(0, 3)
                        },
                        RemovedComment {
                            source: Span::new(3, 10),
                            kind: Documentation
                        },
                        SyntheticWhitespace {
                            lexical: Span::new(3, 4),
                            anchor: Span::new(9, 10)
                        },
                        Original {
                            lexical: Span::new(4, 5),
                            source: Span::new(10, 11)
                        },
                        RemovedComment {
                            source: Span::new(11, 19),
                            kind: MultiLine
                        },
                        SyntheticWhitespace {
                            lexical: Span::new(5, 6),
                            anchor: Span::new(11, 19)
                        },
                        Original {
                            lexical: Span::new(6, 8),
                            source: Span::new(19, 21)
                        },
                    ]
                },
            }
        ))
    );
    assert_eq!(std::fs::read(&path).unwrap(), raw.as_bytes());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_native_lexical_delegated_errors_edit_restore_and_complete_diagnostics() {
    use mizar_doc::artifact_reader::read_native_lexical_source;
    use mizar_lexer::{
        CommentKind, CommentTrivia, PreprocessedLexicalSource, SourcePreprocessDiagnostic,
        SourcePreprocessDiagnosticCode as Code, SourcePreprocessDiagnosticPayload as Payload,
        SourcePreprocessMap, SourcePreprocessMapSegment::*,
        SourcePreprocessRecoveryHint as Recovery, SourceSpan as Span,
    };
    use mizar_session::{hash_text, source::SourcePathError};
    use std::io::ErrorKind;
    let (root, _, _) = doc_published_fixture();
    let text = "λ\r::=μ\n";
    let expected_hash = hash_text(text);
    let path = root.join("src/source.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    assert_eq!(
        read_native_lexical_source(&root, &path, expected_hash).unwrap(),
        None
    );
    assert!(!path.exists());
    let missing_root = root.join("absent");
    let error =
        read_native_lexical_source(&missing_root, "src/source.miz", expected_hash).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert_eq!(
        error.get_ref().unwrap().downcast_ref::<SourcePathError>(),
        Some(&SourcePathError::PackageRootUnavailable {
            path: missing_root,
            kind: ErrorKind::NotFound
        })
    );
    std::fs::write(&path, [0xff]).unwrap();
    let error = read_native_lexical_source(&root, &path, expected_hash).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    let utf8 = error
        .get_ref()
        .unwrap()
        .downcast_ref::<std::str::Utf8Error>()
        .unwrap();
    assert_eq!((utf8.valid_up_to(), utf8.error_len()), (0, Some(1)));
    assert_eq!(std::fs::read(&path).unwrap(), [0xff]);
    let edited = "λ\r::=edited\n";
    std::fs::write(&path, edited).unwrap();
    let error = read_native_lexical_source(&root, &path, expected_hash).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "native source hash mismatch");
    assert_eq!(std::fs::read(&path).unwrap(), edited.as_bytes());
    std::fs::write(&path, text).unwrap();
    assert_eq!(
        read_native_lexical_source(&root, &path, expected_hash).unwrap(),
        Some((
            text.into(),
            None,
            PreprocessedLexicalSource {
                lexical_text: "λ\r\n".into(),
                comments: vec![CommentTrivia {
                    kind: CommentKind::MultiLine,
                    lexeme: "::=μ\n".into(),
                    span: Span::new(3, 9)
                }],
                diagnostics: vec![
                    SourcePreprocessDiagnostic {
                        code: Code::NonAsciiCode,
                        message: "code regions must be ASCII before lexing".into(),
                        span: Span::new(0, 2),
                        payload: Payload::NonAsciiCode {
                            character: 'λ',
                            utf8_len: 2
                        }
                    },
                    SourcePreprocessDiagnostic {
                        code: Code::CarriageReturn,
                        message: "source text must be LF-only before lexing".into(),
                        span: Span::new(2, 3),
                        payload: Payload::CarriageReturn {
                            recovery: Recovery::NormalizeCrLfBeforeLexerEntry
                        }
                    },
                    SourcePreprocessDiagnostic {
                        code: Code::UnterminatedMultiLineComment,
                        message: "unterminated multi-line comment".into(),
                        span: Span::new(3, 9),
                        payload: Payload::UnterminatedMultiLineComment {
                            opener: Span::new(3, 6),
                            recovery: Recovery::PreserveNewlinesAndDropCommentText
                        }
                    },
                ],
                preprocess_map: SourcePreprocessMap {
                    segments: vec![
                        Original {
                            lexical: Span::new(0, 3),
                            source: Span::new(0, 3)
                        },
                        RemovedComment {
                            source: Span::new(3, 9),
                            kind: CommentKind::MultiLine
                        },
                        SyntheticWhitespace {
                            lexical: Span::new(3, 4),
                            anchor: Span::new(8, 9)
                        },
                    ]
                },
            }
        ))
    );
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    std::fs::remove_dir_all(root).unwrap();
}

fn doc_q1_publish(
    root: &Path,
    manifest: &mut mizar_artifact::manifest::ArtifactManifest,
    artifacts: &mut [mizar_artifact::verified_artifact::VerifiedArtifact],
    index: usize,
    text: Option<&str>,
) -> (mizar_artifact::store::CanonicalJson, mizar_session::Hash) {
    use mizar_artifact::{
        comment_projection::*, manifest::write_manifest_file, module_summary::SourceRangeSummary,
        store::*,
    };
    let artifact = &mut artifacts[index];
    artifact.schema_version = SchemaVersion::new(1, 2);
    artifact.source_hash = mizar_session::hash_text(text.unwrap_or("unavailable comments"));
    artifact.provenance.captured_source = Some((
        mizar_session::SourceId::from_nonportable_provenance_str(
            "mizar-session-source-nonportable-v1:0000000000000001",
        )
        .unwrap(),
        mizar_session::SourceOrigin::Disk,
        artifact.source_hash,
    ));
    let zero = SourceRangeSummary {
        start_byte: 0,
        end_byte: 0,
    };
    for export in &mut artifact.exports {
        export.source_range = zero;
    }
    for expression in &mut artifact.expressions {
        expression.source_range = zero;
    }
    for diagnostic in &mut artifact.diagnostics {
        diagnostic.primary_range = Some(zero);
        for related in &mut diagnostic.related {
            related.source_range = zero;
        }
    }
    for obligation in &mut artifact.obligations {
        obligation.source_range = zero;
    }
    artifact.refresh_hashes().unwrap();
    let comments = text.map_or(CanonicalJson::Null, |text| {
        let whole = CanonicalJson::array([
            CanonicalJson::integer(0),
            CanonicalJson::integer(text.len() as i64),
        ]);
        CanonicalJson::object([
            ("original", CanonicalJson::string(text)),
            ("loaded", CanonicalJson::string(text)),
            ("lexical", CanonicalJson::string("")),
            (
                "loading",
                CanonicalJson::array([CanonicalJson::array([
                    CanonicalJson::string("original"),
                    whole.clone(),
                    whole.clone(),
                ])]),
            ),
            (
                "preprocess",
                CanonicalJson::array(if text.is_empty() {
                    vec![]
                } else {
                    vec![CanonicalJson::array([
                        CanonicalJson::string("removed"),
                        CanonicalJson::Null,
                        whole.clone(),
                        CanonicalJson::string("documentation"),
                    ])]
                }),
            ),
            (
                "comments",
                CanonicalJson::array(if text.is_empty() {
                    vec![]
                } else {
                    vec![CanonicalJson::array([
                        CanonicalJson::string("documentation"),
                        whole,
                        CanonicalJson::string(text),
                    ])]
                }),
            ),
            ("whitespace", CanonicalJson::array([])),
            ("landmarks", CanonicalJson::array([])),
        ])
        .unwrap()
    });
    let value = CommentedArtifact {
        artifact: artifact.clone(),
        comments: comments.clone(),
    };
    let entry = &mut manifest.modules[index];
    let write = write_published_artifact(
        root,
        &PublishedArtifactPath::new(&entry.artifact_file).unwrap(),
        &commented_artifact_json(&value).unwrap(),
        &artifact_hash_domain(
            COMMENTED_ARTIFACT_SCHEMA_FAMILY,
            COMMENTED_ARTIFACT_SCHEMA_VERSION,
        ),
        &artifact_hash_excluded_paths(),
    )
    .unwrap();
    entry.module = artifact.module.clone();
    entry.source_file = artifact.source_file.clone();
    entry.source_hash = artifact.source_hash;
    for (reference, digest) in [
        (&mut entry.artifact_hash, write.artifact_hash),
        (
            &mut entry.interface_hash,
            value.compute_interface_hash().unwrap(),
        ),
        (
            &mut entry.implementation_hash,
            value.compute_implementation_hash().unwrap(),
        ),
    ] {
        reference.schema_family = COMMENTED_ARTIFACT_SCHEMA_FAMILY.into();
        reference.schema_version = COMMENTED_ARTIFACT_SCHEMA_VERSION;
        reference.digest = digest;
    }
    (
        comments,
        write_manifest_file(root, manifest).unwrap().artifact_hash,
    )
}

fn doc_q1_request(
    root: &Path,
    manifest: &mizar_artifact::manifest::ArtifactManifest,
    hash: mizar_session::Hash,
) -> mizar_doc::doc_build::DocBuildRequest {
    use mizar_doc::doc_build::*;
    DocBuildRequest {
        profile: Phase16Profile {
            render_docs: true,
            extract_code: false,
            fail_on_doc_warnings: false,
            fail_on_extraction_warnings: false,
            include_private_docs: false,
        },
        publications: vec![DocPublicationRequest {
            package: manifest.package.clone(),
            artifact_root: root.into(),
            expected_manifest_hash: hash,
            output_dir: root.join("out"),
            source_bundle: Some(root.join("absent-native-source")),
            dependency_indexes: None,
            import_order: BTreeMap::new(),
        }],
    }
}

#[test]
fn doc_q1_mixed_publication_preserves_complete_inputs_and_readers() {
    use mizar_artifact::{manifest::*, store::CanonicalJson};
    use mizar_doc::{artifact_reader::*, doc_build::*};
    let (root, mut manifest, mut artifacts, summaries, _) =
        doc_build_summary_fixture("doc-q1-mixed", false, false);
    let mut commented = artifacts[0].clone();
    commented.module.module_path = "module_2".into();
    artifacts.push(commented);
    let mut entry = manifest.modules[0].clone();
    entry.artifact_file = "modules/commented.json".into();
    entry.module_summary_file = None;
    entry.module_summary_hash = None;
    entry.module_summary_interface_hash = None;
    manifest.modules.push(entry);
    let (projection, hash) = doc_q1_publish(&root, &mut manifest, &mut artifacts, 2, Some("::: λ"));
    let paths = std::iter::once("artifact-manifest.json".into())
        .chain(
            manifest
                .modules
                .iter()
                .map(|entry| entry.artifact_file.clone()),
        )
        .chain(
            manifest
                .modules
                .iter()
                .filter_map(|entry| entry.module_summary_file.clone()),
        )
        .chain(
            manifest
                .modules
                .iter()
                .flat_map(|entry| entry.proof_witnesses.iter().map(|w| w.witness_path.clone())),
        )
        .collect::<Vec<String>>();
    let before = paths
        .iter()
        .map(|path| std::fs::read(root.join(path)).unwrap())
        .collect::<Vec<_>>();
    let expected = read_manifest_file(&root, Default::default()).unwrap();
    let (actual, loaded) = read_published_artifacts_with_comments(&root, hash).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(actual.artifact_hash, hash);
    assert_eq!(actual.manifest, manifest);
    assert_eq!(
        loaded,
        vec![
            (artifacts[0].clone(), CanonicalJson::Null),
            (artifacts[1].clone(), CanonicalJson::Null),
            (artifacts[2].clone(), projection)
        ]
    );
    assert_eq!(
        read_published_artifacts(&root, hash).unwrap(),
        (expected.clone(), artifacts.clone())
    );
    let (export_manifest, exports) = read_published_export_index(&root, hash).unwrap();
    assert_eq!(export_manifest, expected);
    for artifact in &artifacts {
        assert_eq!(exports[&artifact.module], artifact.exports);
    }
    let (summary_manifest, indexed) = read_published_module_summary_index(&root, hash).unwrap();
    assert_eq!(summary_manifest, expected);
    for summary in &summaries {
        assert_eq!(indexed[&summary.module], Some(summary.clone()));
    }
    assert_eq!(indexed[&artifacts[2].module], None);
    let label = &summaries[0].exported_labels[0];
    let (label_manifest, candidates) =
        read_published_label_export_candidates(&root, hash, &summaries[0].module, label).unwrap();
    assert_eq!(label_manifest, expected);
    assert_eq!(
        candidates,
        Some(
            artifacts[0]
                .exports
                .iter()
                .filter(|export| export.fully_qualified_name == label.owner_fully_qualified_name)
                .cloned()
                .collect()
        )
    );
    assert_eq!(
        paths
            .iter()
            .map(|path| std::fs::read(root.join(path)).unwrap())
            .collect::<Vec<_>>(),
        before
    );
    assert!(!root.join("out").exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_q1_availability_and_empty_doc_lines_remain_distinct_without_source() {
    use mizar_artifact::store::CanonicalJson;
    use mizar_doc::artifact_reader::read_published_artifacts_with_comments;
    let mut projections = Vec::new();
    for text in [None, Some(""), Some(":::")] {
        let (root, mut manifest, mut artifacts) = doc_published_fixture();
        let (projection, hash) = doc_q1_publish(&root, &mut manifest, &mut artifacts, 0, text);
        assert!(!root.join(&manifest.modules[0].source_file).exists());
        let (loaded_manifest, loaded) =
            read_published_artifacts_with_comments(&root, hash).unwrap();
        assert_eq!(loaded_manifest.manifest, manifest);
        assert_eq!(loaded[0], (artifacts[0].clone(), projection.clone()));
        assert_eq!(loaded[1].1, CanonicalJson::Null);
        projections.push(projection);
        std::fs::remove_dir_all(root).unwrap();
    }
    assert_eq!(projections[0], CanonicalJson::Null);
    assert_ne!(projections[0], projections[1]);
    assert_ne!(projections[1], projections[2]);
    let CanonicalJson::Object(empty) = &projections[1] else {
        panic!("available-empty projection")
    };
    assert_eq!(empty["comments"], CanonicalJson::array([]));
    let CanonicalJson::Object(line) = &projections[2] else {
        panic!("present empty documentation line")
    };
    assert_eq!(
        line["comments"],
        CanonicalJson::array([CanonicalJson::array([
            CanonicalJson::string("documentation"),
            CanonicalJson::array([CanonicalJson::integer(0), CanonicalJson::integer(3)]),
            CanonicalJson::string(":::"),
        ])])
    );
}

#[test]
fn doc_q1_bound_plans_keep_projections_full_identity_empty_modules_and_replay() {
    use mizar_artifact::store::CanonicalJson;
    use mizar_doc::doc_build::*;
    let (left, mut lm, mut la, _) = doc_build_case_fixture("doc-q1-left");
    let (right, mut rm, mut ra, _) = doc_build_case_fixture("doc-q1-right");
    la[0].exports.clear();
    let (lp, lh) = doc_q1_publish(&left, &mut lm, &mut la, 0, Some("::: left"));
    let (rp, rh) = doc_q1_publish(&right, &mut rm, &mut ra, 0, Some("::: right"));
    let (registry, request_id, snapshot, workspace) =
        doc_build_registry(&[(&left, &lm, &la), (&right, &rm, &ra)]);
    let mut request = doc_q1_request(&left, &lm, lh);
    request
        .publications
        .extend(doc_q1_request(&right, &rm, rh).publications);
    let plans = build_doc_plans(&registry, request_id, snapshot.id, &workspace, &request).unwrap();
    let mut reversed = request.clone();
    reversed.publications.reverse();
    assert_eq!(
        plans,
        build_doc_plans(&registry, request_id, snapshot.id, &workspace, &reversed).unwrap()
    );
    for (plan, manifest, artifacts, projection, hash) in [
        (&plans[0], &lm, &la, &lp, lh),
        (&plans[1], &rm, &ra, &rp, rh),
    ] {
        assert_eq!(plan.manifest.manifest, *manifest);
        assert_eq!(plan.manifest.artifact_hash, hash);
        assert_eq!(plan.request.expected_manifest_hash, hash);
        assert_eq!(plan.snapshot, snapshot.id);
        assert_eq!(plan.build_request, request_id);
        assert_eq!(plan.index.modules.len(), 2);
        for (index, entry) in manifest.modules.iter().enumerate() {
            let module = &plan.index.modules[&entry.module];
            assert_eq!(&module.artifact, entry);
            assert_eq!(module.exports, artifacts[index].exports);
            assert_eq!(
                &module.comment_projection,
                if index == 0 {
                    projection
                } else {
                    &CanonicalJson::Null
                }
            );
        }
    }
    assert_eq!(la[0].module.module_path, ra[0].module.module_path);
    assert_ne!(la[0].module, ra[0].module);
    assert!(plans[0].index.modules[&la[0].module].exports.is_empty());
    assert!(!plans[0].index.modules.contains_key(&ra[0].module));
    std::fs::remove_dir_all(left).unwrap();
    std::fs::remove_dir_all(right).unwrap();
}

#[test]
fn doc_q1_malformed_maps_and_declared_profiles_keep_lower_refusals() {
    use mizar_artifact::{
        comment_projection::*, manifest::*, store::*, verified_artifact::VerifiedArtifactError,
    };
    use mizar_doc::artifact_reader::read_published_artifacts_with_comments;
    let (root, mut manifest, mut artifacts) = doc_published_fixture();
    doc_q1_publish(&root, &mut manifest, &mut artifacts, 0, Some("::: valid"));
    let path = PublishedArtifactPath::new(&manifest.modules[0].artifact_file).unwrap();
    let domain = artifact_hash_domain(
        COMMENTED_ARTIFACT_SCHEMA_FAMILY,
        COMMENTED_ARTIFACT_SCHEMA_VERSION,
    );
    let original = read_published_artifact(&root, &path, Default::default())
        .unwrap()
        .value;
    for case in 0..4 {
        let mut bad = manifest.clone();
        let mut json = original.clone();
        if case < 2 {
            let CanonicalJson::Object(fields) = &mut json else {
                unreachable!()
            };
            if case == 0 {
                fields.insert("comments".into(), CanonicalJson::array([]));
            } else {
                let CanonicalJson::Object(comments) = fields.get_mut("comments").unwrap() else {
                    unreachable!()
                };
                comments.insert("loading".into(), CanonicalJson::array([]));
            }
        } else if case == 2 {
            bad.modules[0].artifact_hash.schema_version = SchemaVersion::new(9, 0);
            bad.modules[0].interface_hash.schema_version = SchemaVersion::new(9, 0);
            bad.modules[0].implementation_hash.schema_version = SchemaVersion::new(9, 0);
        } else {
            bad.modules[0].interface_hash.schema_family = "mizar/verified-artifact".into();
        }
        bad.modules[0].artifact_hash.digest = write_published_artifact(
            &root,
            &path,
            &json,
            &domain,
            &artifact_hash_excluded_paths(),
        )
        .unwrap()
        .artifact_hash;
        let mut manifest_json = artifact_manifest_json(&manifest).unwrap();
        let CanonicalJson::Object(fields) = &mut manifest_json else {
            unreachable!()
        };
        let CanonicalJson::Array(modules) = fields.get_mut("modules").unwrap() else {
            unreachable!()
        };
        let CanonicalJson::Object(entry) = &mut modules[0] else {
            unreachable!()
        };
        entry.insert(
            "artifact_hash".into(),
            CanonicalJson::string(bad.modules[0].artifact_hash.to_artifact_hash_string()),
        );
        entry.insert(
            "interface_hash".into(),
            CanonicalJson::string(bad.modules[0].interface_hash.to_artifact_hash_string()),
        );
        entry.insert(
            "implementation_hash".into(),
            CanonicalJson::string(bad.modules[0].implementation_hash.to_artifact_hash_string()),
        );
        let hash = write_published_artifact(
            &root,
            &PublishedArtifactPath::new("artifact-manifest.json").unwrap(),
            &manifest_json,
            &manifest_hash_domain(manifest.schema_version),
            &[],
        )
        .unwrap()
        .artifact_hash;
        let lower = read_manifest_file(
            &root,
            ManifestFileReadOptions {
                expected_manifest_hash: Some(hash),
                validate_references: true,
                validate_witness_files: true,
                ..Default::default()
            },
        )
        .unwrap_err();
        let error = read_published_artifacts_with_comments(&root, hash).unwrap_err();
        assert_eq!(error, lower, "case {case}");
        let expected_layer = match &error {
            ManifestError::VerifiedArtifact {
                path: failed,
                error,
            } if failed == path.as_str() => match (case, error.as_ref()) {
                (0, VerifiedArtifactError::UnexpectedType { path, .. }) => path == "$.comments",
                (1, VerifiedArtifactError::InvalidField { path, .. }) => {
                    path == "$.comments.loading"
                }
                _ => false,
            },
            ManifestError::InvalidHash { path, .. } => {
                path == if case == 2 {
                    "$.modules[0].artifact_hash"
                } else {
                    "$.modules[0].interface_hash"
                } && case >= 2
            }
            _ => false,
        };
        assert!(expected_layer, "case {case}: {error:?}");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc_q1_bound_plans_refuse_hash_source_package_provenance_request_and_snapshot() {
    use mizar_artifact::manifest::write_manifest_file;
    use mizar_doc::doc_build::*;
    let (root, mut manifest, mut artifacts, _) = doc_build_case_fixture("doc-q1-binding");
    let (_, hash) = doc_q1_publish(&root, &mut manifest, &mut artifacts, 0, Some("::: bound"));
    let (registry, request_id, snapshot, workspace) =
        doc_build_registry(&[(&root, &manifest, &artifacts)]);
    let request = doc_q1_request(&root, &manifest, hash);
    assert!(build_doc_plans(&registry, request_id, snapshot.id, &workspace, &request).is_ok());
    let mut wrong = request.clone();
    wrong.publications[0].expected_manifest_hash = mizar_session::hash_text("wrong selection");
    assert!(matches!(
        build_doc_plans(&registry, request_id, snapshot.id, &workspace, &wrong),
        Err(DocBuildError::Publication(_))
    ));
    wrong = request.clone();
    wrong.publications[0].package.package_id = "wrong package".into();
    assert!(matches!(
        build_doc_plans(&registry, request_id, snapshot.id, &workspace, &wrong),
        Err(DocBuildError::Binding(_))
    ));
    let other_id = mizar_session::InMemorySessionIdAllocator::new();
    other_id.next_request_id().unwrap();
    assert!(matches!(
        build_doc_plans(
            &registry,
            other_id.next_request_id().unwrap(),
            snapshot.id,
            &workspace,
            &request
        ),
        Err(DocBuildError::Binding(_))
    ));
    let (bad_root, mut bad_manifest, mut bad_artifacts, _) =
        doc_build_case_fixture("doc-q1-binding");
    let (_, bad_hash) = doc_q1_publish(
        &bad_root,
        &mut bad_manifest,
        &mut bad_artifacts,
        0,
        Some("::: changed source"),
    );
    let mut later_bad = request.clone();
    later_bad
        .publications
        .extend(doc_q1_request(&bad_root, &bad_manifest, bad_hash).publications);
    assert!(matches!(
        build_doc_plans(&registry, request_id, snapshot.id, &workspace, &later_bad),
        Err(DocBuildError::Binding(_))
    ));
    let mut provenance = manifest.clone();
    provenance.toolchain.push_str("-wrong");
    let provenance_hash = write_manifest_file(&root, &provenance)
        .unwrap()
        .artifact_hash;
    assert!(matches!(
        build_doc_plans(
            &registry,
            request_id,
            snapshot.id,
            &workspace,
            &doc_q1_request(&root, &provenance, provenance_hash)
        ),
        Err(DocBuildError::Binding(_))
    ));
    write_manifest_file(&root, &manifest).unwrap();
    registry
        .create_snapshot(
            request_id,
            mizar_session::SnapshotInput {
                workspace_root: workspace.clone(),
                source_versions: snapshot.source_versions.clone(),
                dependency_artifacts: snapshot.dependency_artifacts.clone(),
                lockfile_hash: snapshot.lockfile_hash,
                toolchain: snapshot.toolchain.clone(),
                verifier_config_hash: mizar_session::hash_text("new snapshot"),
            },
        )
        .unwrap();
    assert!(matches!(
        build_doc_plans(&registry, request_id, snapshot.id, &workspace, &request),
        Err(DocBuildError::Binding(_))
    ));
    std::fs::remove_dir_all(root).unwrap();
    std::fs::remove_dir_all(bad_root).unwrap();
}

#[test]
fn doc_q1_comment_only_republication_preserves_old_plans_and_refuses_old_bindings() {
    use mizar_doc::{artifact_reader::read_published_artifacts_with_comments, doc_build::*};
    let (root, mut manifest, mut artifacts, _) = doc_build_case_fixture("doc-q1-change");
    let (old_projection, old_hash) =
        doc_q1_publish(&root, &mut manifest, &mut artifacts, 0, Some("::: old"));
    let old_manifest = manifest.clone();
    let old_artifacts = artifacts.clone();
    let (registry, request_id, old_snapshot, workspace) =
        doc_build_registry(&[(&root, &manifest, &artifacts)]);
    let old_request = doc_q1_request(&root, &manifest, old_hash);
    let old_plan = build_doc_plans(
        &registry,
        request_id,
        old_snapshot.id,
        &workspace,
        &old_request,
    )
    .unwrap();
    let saved = old_plan.clone();
    let (projection, hash) =
        doc_q1_publish(&root, &mut manifest, &mut artifacts, 0, Some("::: new"));
    assert_ne!(old_hash, hash);
    assert_ne!(old_artifacts[0].source_hash, artifacts[0].source_hash);
    assert_ne!(old_projection, projection);
    assert_eq!(
        old_manifest.modules[0].interface_hash,
        manifest.modules[0].interface_hash
    );
    assert!(read_published_artifacts_with_comments(&root, old_hash).is_err());
    let request = doc_q1_request(&root, &manifest, hash);
    assert!(matches!(
        build_doc_plans(&registry, request_id, old_snapshot.id, &workspace, &request),
        Err(DocBuildError::Binding(_))
    ));
    let mut input = mizar_session::SnapshotInput {
        workspace_root: workspace.clone(),
        source_versions: old_snapshot.source_versions.clone(),
        dependency_artifacts: old_snapshot.dependency_artifacts.clone(),
        lockfile_hash: old_snapshot.lockfile_hash,
        toolchain: old_snapshot.toolchain.clone(),
        verifier_config_hash: old_snapshot.verifier_config_hash,
    };
    input.source_versions[0].source_hash = artifacts[0].source_hash;
    let (current, _) = registry.create_snapshot(request_id, input).unwrap();
    let plans = build_doc_plans(&registry, request_id, current.id, &workspace, &request).unwrap();
    assert_eq!(plans[0].manifest.artifact_hash, hash);
    assert_eq!(
        plans[0].index.modules[&artifacts[0].module].comment_projection,
        projection
    );
    assert_eq!(
        plans[0].index.modules[&artifacts[0].module]
            .artifact
            .source_hash,
        artifacts[0].source_hash
    );
    assert!(build_doc_plans(&registry, request_id, old_snapshot.id, &workspace, &request).is_err());
    assert_eq!(old_plan, saved);
    assert_eq!(
        old_plan[0].index.modules[&old_artifacts[0].module].comment_projection,
        old_projection
    );
    std::fs::remove_dir_all(root).unwrap();
}

fn doc7_range(start: usize, end: usize) -> mizar_artifact::store::CanonicalJson {
    use mizar_artifact::store::CanonicalJson as J;
    J::array([J::integer(start as i64), J::integer(end as i64)])
}

fn doc7_landmark(
    kind: &str,
    start: usize,
    end: usize,
    parent: Option<usize>,
    export: Option<&mizar_artifact::verified_artifact::VerifiedExport>,
) -> mizar_artifact::store::CanonicalJson {
    use mizar_artifact::store::CanonicalJson as J;
    J::array([
        J::string(kind),
        doc7_range(start, end),
        parent.map_or(J::Null, |p| J::integer(p as i64)),
        J::Bool(false),
        export.map_or(J::Null, |e| {
            J::array([J::string(&e.origin_id), J::string(&e.fully_qualified_name)])
        }),
    ])
}

fn doc7_projection(
    original: &str,
    landmarks: Vec<mizar_artifact::store::CanonicalJson>,
) -> mizar_artifact::store::CanonicalJson {
    use mizar_artifact::store::CanonicalJson as J;
    use mizar_lexer::{CommentKind, SourcePreprocessMapSegment as P};
    use mizar_session::LoadingMapSegment as L;
    let (loaded, loading) = mizar_session::normalize_source_text(original);
    let lexical = mizar_lexer::preprocess_source_for_lexing(&loaded);
    assert!(lexical.diagnostics.is_empty());
    let kind = |kind| match kind {
        CommentKind::SingleLine => "single_line",
        CommentKind::MultiLine => "multi_line",
        CommentKind::Documentation => "documentation",
        _ => unreachable!(),
    };
    let loading = loading.unwrap_or_else(|| {
        vec![L::Original {
            loaded: mizar_session::TextRange::new(0, loaded.len()),
            original: mizar_session::TextRange::new(0, original.len()),
        }]
    });
    J::object([
        ("original", J::string(original)),
        ("loaded", J::string(&loaded)),
        ("lexical", J::string(&lexical.lexical_text)),
        (
            "loading",
            J::array(loading.into_iter().map(|segment| {
                let (kind, output, input) = match segment {
                    L::Original { loaded, original } => ("original", Some(loaded), original),
                    L::NormalizedNewline { loaded, original } => {
                        ("newline", Some(loaded), original)
                    }
                    L::RemovedLeadingBom { original } => ("bom", None, original),
                    _ => unreachable!(),
                };
                J::array([
                    J::string(kind),
                    output.map_or(J::Null, |r| doc7_range(r.start, r.end)),
                    doc7_range(input.start, input.end),
                ])
            })),
        ),
        (
            "preprocess",
            J::array(lexical.preprocess_map.segments.iter().map(|segment| {
                let (tag, output, input, comment) = match *segment {
                    P::Original { lexical, source } => ("original", Some(lexical), source, J::Null),
                    P::RemovedComment { source, kind: k } => {
                        ("removed", None, source, J::string(kind(k)))
                    }
                    P::SyntheticWhitespace { lexical, anchor } => {
                        ("synthetic", Some(lexical), anchor, J::Null)
                    }
                    _ => unreachable!(),
                };
                J::array([
                    J::string(tag),
                    output.map_or(J::Null, |r| doc7_range(r.start, r.end)),
                    doc7_range(input.start, input.end),
                    comment,
                ])
            })),
        ),
        (
            "comments",
            J::array(lexical.comments.iter().map(|c| {
                J::array([
                    J::string(kind(c.kind)),
                    doc7_range(c.span.start, c.span.end),
                    J::string(&c.lexeme),
                ])
            })),
        ),
        (
            "whitespace",
            J::array(
                loaded
                    .char_indices()
                    .filter(|&(at, ch)| {
                        ch.is_whitespace()
                            && !lexical
                                .comments
                                .iter()
                                .any(|c| c.span.start <= at && at < c.span.end)
                    })
                    .map(|(at, ch)| doc7_range(at, at + ch.len_utf8())),
            ),
        ),
        ("landmarks", J::array(landmarks)),
    ])
    .unwrap()
}

// Publish real Session normalization and Lexer preprocessing through Artifact's
// codec and Doc's bound-plan reader. Structural verifier metadata permits cases
// (missing labels, recovery, competing targets) a successful producer cannot emit.
fn doc7_fixture(
    package: &str,
    original: &str,
    target: Option<(&str, &str, &str)>,
    adjust: impl FnOnce(
        &mut mizar_artifact::verified_artifact::VerifiedArtifact,
        &mut mizar_artifact::module_summary::ModuleSummary,
        &mut Vec<mizar_artifact::store::CanonicalJson>,
    ),
) -> (
    PathBuf,
    mizar_doc::doc_build::DocBuildPlan,
    mizar_session::LoadedSource,
) {
    use mizar_artifact::{comment_projection::*, manifest::*, module_summary::*, store::*};
    use mizar_session::{DiskSourceLoader, SourceLoader};
    let (root, mut manifest, mut artifacts, mut summaries, _) =
        doc_build_summary_fixture(package, true, false);
    let path = root.join("src/source.miz");
    std::fs::write(&path, original).unwrap();
    let loader = DiskSourceLoader::new(&root);
    let source = loader
        .load(
            snapshot_id(40_007),
            mizar_session::SourceInput {
                package_id: mizar_session::PackageId::new(package),
                module_path: mizar_session::ModulePath::new("module_0"),
                normalized_path: loader.normalize_path(&root, &path).unwrap(),
                edition: mizar_session::Edition::new(artifacts[0].module.language_edition.clone()),
                origin: mizar_session::SourceOriginInput::Disk { path },
            },
            &mizar_session::InMemorySessionIdAllocator::new(),
        )
        .unwrap();
    doc_q1_publish(&root, &mut manifest, &mut artifacts, 0, None);
    let artifact = &mut artifacts[0];
    artifact.source_hash = source.source_hash;
    manifest.modules[0].source_hash = source.source_hash;
    artifact.provenance.captured_source =
        Some((source.source_id, source.origin.clone(), source.source_hash));
    let summary = &mut summaries[0];
    summary.source_hash = source.source_hash;
    let mut landmarks = Vec::new();
    if let Some((kind, syntax, body)) = target {
        let start = source.text.find(body).unwrap();
        let lexical = mizar_lexer::preprocess_source_for_lexing(&source.text).lexical_text;
        let lexical_start = lexical.find(body).unwrap();
        let export = &mut artifact.exports[0];
        export.export_kind = kind.into();
        export.proof_status = Some(
            if matches!(kind, "definition" | "functor" | "redefinition") {
                mizar_artifact::verified_artifact::ExportProofStatus::NotRequired
            } else {
                mizar_artifact::verified_artifact::ExportProofStatus::Accepted
            },
        );
        export.source_range = SourceRangeSummary {
            start_byte: lexical_start as u64,
            end_byte: (lexical_start + body.len()) as u64,
        };
        summary.exported_labels.push(ExportedLabelSummary {
            origin_id: "stored-label-origin".into(),
            label: "StoredLabel".into(),
            owner_fully_qualified_name: export.fully_qualified_name.clone(),
            visibility: "public".into(),
            source_range: export.source_range,
            target_kind: match kind {
                "functor" | "redefinition" => "definition",
                "lemma" => "theorem",
                _ => kind,
            }
            .into(),
        });
        landmarks.push(doc7_landmark(
            syntax,
            start,
            start + body.len(),
            None,
            Some(export),
        ));
    }
    adjust(artifact, summary, &mut landmarks);
    artifact.refresh_hashes().unwrap();
    summary.refresh_interface_hash().unwrap();
    let summary_path =
        PublishedArtifactPath::new(manifest.modules[0].module_summary_file.as_ref().unwrap())
            .unwrap();
    let summary_write = write_published_artifact(
        &root,
        &summary_path,
        &module_summary_json(summary).unwrap(),
        &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version),
        &[],
    )
    .unwrap();
    let entry = &mut manifest.modules[0];
    entry.module_summary_hash.as_mut().unwrap().digest = summary_write.artifact_hash;
    entry.module_summary_interface_hash.as_mut().unwrap().digest = summary.interface_hash;
    let commented = CommentedArtifact {
        artifact: artifact.clone(),
        comments: doc7_projection(original, landmarks),
    };
    let write = write_published_artifact(
        &root,
        &PublishedArtifactPath::new(&entry.artifact_file).unwrap(),
        &commented_artifact_json(&commented).unwrap(),
        &artifact_hash_domain(
            COMMENTED_ARTIFACT_SCHEMA_FAMILY,
            COMMENTED_ARTIFACT_SCHEMA_VERSION,
        ),
        &artifact_hash_excluded_paths(),
    )
    .unwrap();
    entry.artifact_hash.digest = write.artifact_hash;
    entry.interface_hash.digest = commented.compute_interface_hash().unwrap();
    entry.implementation_hash.digest = commented.compute_implementation_hash().unwrap();
    let hash = write_manifest_file(&root, &manifest).unwrap().artifact_hash;
    let (registry, request, snapshot, workspace) =
        doc_build_registry(&[(&root, &manifest, &artifacts)]);
    let mut plans = mizar_doc::doc_build::build_doc_plans(
        &registry,
        request,
        snapshot.id,
        &workspace,
        &doc_q1_request(&root, &manifest, hash),
    )
    .unwrap();
    (root, plans.remove(0), source)
}

fn doc7_attach(
    plan: &mizar_doc::doc_build::DocBuildPlan,
) -> mizar_doc::comments::CommentAttachments<'_> {
    let module = plan
        .index
        .modules
        .keys()
        .find(|m| m.module_path == "module_0")
        .unwrap();
    mizar_doc::comments::attach_comments(plan, module, None).unwrap()
}

fn doc7_codes(result: &mizar_doc::comments::CommentAttachments<'_>) -> Vec<String> {
    result
        .warnings
        .iter()
        .map(|w| w.code().to_string())
        .collect()
}

#[test]
fn doc7_module_prefix_keeps_separated_raw_blocks_module_only() {
    use mizar_doc::comments::CommentTarget;
    let text = " \t\n:: preface\n::: first λ\n  :::\n\t::: third\n\n::: second block\n::= separator =::\n::: final block\ntheorem T: true;\n";
    let (root, plan, _) = doc7_fixture(
        "doc7",
        text,
        Some(("theorem", "TheoremItem", "theorem T: true;")),
        |_, _, _| {},
    );
    let result = doc7_attach(&plan);
    assert!(result.available());
    assert!(result.warnings.is_empty());
    assert_eq!(result.blocks.len(), 3);
    assert_eq!(
        result
            .blocks
            .iter()
            .map(|b| b.lines.len())
            .collect::<Vec<_>>(),
        [3, 1, 1]
    );
    for block in &result.blocks {
        assert!(matches!(block.target, Some(CommentTarget::Module)));
        assert!(block.candidates.is_empty());
        let raw = &text[block.range.start..block.range.end];
        assert!(raw.starts_with(":::"));
        assert!(!raw.contains("separator"));
    }
    assert!(
        result
            .blocks
            .windows(2)
            .all(|b| b[0].range.end < b[1].range.start)
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc7_exact_named_targets_use_original_export_and_labels_with_attached_annotation() {
    use mizar_doc::comments::CommentTarget;
    for (kind, syntax, source_body, labels, annotated) in [
        (
            "functor",
            "FunctorDefinition",
            "func f -> object equals x;",
            true,
            true,
        ),
        (
            "redefinition",
            "FunctorRedefinition",
            "redefine func f -> object equals x;",
            true,
            true,
        ),
        ("theorem", "TheoremItem", "theorem T: true;", true, true),
        ("theorem", "TheoremItem", "public\ntheorem T: true;", true, true),
        ("theorem", "TheoremItem", "public theorem T: true;", true, false),
        ("theorem", "TheoremItem", "public\ntheorem T: true;", true, false),
        ("lemma", "LemmaItem", "lemma T: true;", true, true),
        (
            "registration",
            "ExistentialRegistration",
            "cluster inhabited for set;",
            true,
            true,
        ),
        ("algorithm", "AlgorithmDefinition", "algorithm A;", true, true),
        ("algorithm", "AlgorithmDefinition", "algorithm A;", false, true),
    ] {
        let body = source_body
            .strip_prefix("public")
            .map(str::trim_start)
            .unwrap_or(source_body);
        let annotation = if annotated {
            "@proof_hint(\"trivial\")\n"
        } else {
            ""
        };
        let text = format!("import X;\n::: item\n{annotation}{source_body}\n");
        let (root, plan, _) = doc7_fixture(
            "doc7",
            &text,
            Some((kind, syntax, body)),
            |artifact, summary, landmarks| {
                if !labels {
                    summary.exported_labels.clear();
                }
                let start = text.find(if annotated { "@" } else { "public" }).unwrap();
                let item_start = text.find(body).unwrap();
                let item_end = item_start + body.len();
                let item = landmarks.pop().unwrap();
                landmarks.push(doc7_landmark(
                    "ImportItem",
                    0,
                    "import X;".len(),
                    None,
                    None,
                ));
                let mut item = item;
                if source_body.starts_with("public") {
                    // parse_visible_item retains these direct children.
                    landmarks.push(doc7_landmark("VisibleItem", start, item_end, None, None));
                    if annotated {
                        landmarks.push(doc7_landmark(
                            "Annotation",
                            start,
                            start + "@proof_hint(\"trivial\")".len(),
                            Some(1),
                            None,
                        ));
                    }
                    let marker = text.find("public").unwrap();
                    landmarks.push(doc7_landmark(
                        "VisibilityMarker",
                        marker,
                        marker + "public".len(),
                        Some(1),
                        None,
                    ));
                    if let mizar_artifact::store::CanonicalJson::Array(row) = &mut item {
                        row[2] = mizar_artifact::store::CanonicalJson::integer(1);
                    }
                    landmarks.push(item);
                } else if matches!(syntax, "TheoremItem" | "LemmaItem") {
                    // parser/module.rs::parse_theorem_item owns leading Annotation
                    // children; its covering_token_range begins at the annotation.
                    if let mizar_artifact::store::CanonicalJson::Array(row) = &mut item {
                        row[1] = doc7_range(start, item_end);
                    }
                    landmarks.push(item);
                    landmarks.push(doc7_landmark(
                        "Annotation",
                        start,
                        item_start - 1,
                        Some(1),
                        None,
                    ));
                } else {
                    landmarks.push(doc7_landmark(
                        "AnnotatedStatement",
                        start,
                        item_end,
                        None,
                        None,
                    ));
                    landmarks.push(doc7_landmark(
                        "Annotation",
                        start,
                        item_start - 1,
                        Some(1),
                        None,
                    ));
                    if let mizar_artifact::store::CanonicalJson::Array(row) = &mut item {
                        row[2] = mizar_artifact::store::CanonicalJson::integer(1);
                    }
                    landmarks.push(item);
                }
                assert_eq!(artifact.exports[0].fully_qualified_name, "fixture::export");
            },
        );
        let result = doc7_attach(&plan);
        assert!(
            result.warnings.is_empty(),
            "{source_body}, labels={labels}, annotated={annotated}: {:?}",
            result.warnings
        );
        assert_eq!(result.blocks.len(), 1);
        let Some(CommentTarget::Item(export)) = result.blocks[0].target else {
            panic!("{kind} did not attach")
        };
        assert!(std::ptr::eq(export, &result.input.exports[0]));
        assert_eq!(export.origin_id, "structural-export");
        assert_eq!(export.fully_qualified_name, "fixture::export");
        assert_eq!(result.blocks[0].lines.len(), 1);
        assert!(!result.blocks[0].candidates.is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn doc7_interruptions_never_skip_to_later_target_and_retain_orphan_text() {
    for interruption in [
        "\n",
        ":: ordinary\n",
        "import Y;\n",
        "reserve x for set;\n",
        "@standalone\n",
        "@proof_hint(\"trivial\")\n\n",
        "@proof_hint(\"trivial\")\n:: interruption\n",
        "@proof_hint(\"trivial\")\n\npublic\n",
        "@proof_hint(\"trivial\")\n:: interruption\npublic\n",
        "@proof_hint(\"trivial\")\npublic\n\n",
        "@proof_hint(\"trivial\")\npublic\n:: interruption\n",
        "public\n\n",
        "public\n:: interruption\n",
        "public\n::= interruption =::\n",
        "",
    ] {
        let trailing = interruption.is_empty();
        let body = "theorem T: true;";
        let text = if trailing {
            "import X;\n::: retained trailing\n".into()
        } else {
            format!("import X;\n::: retained\n{interruption}{body}\n")
        };
        let (root, plan, _) = doc7_fixture(
            "doc7",
            &text,
            (!trailing).then_some(("theorem", "TheoremItem", body)),
            |_, _, landmarks| {
                let mut target = landmarks.pop();
                landmarks.push(doc7_landmark(
                    "ImportItem",
                    0,
                    "import X;".len(),
                    None,
                    None,
                ));
                if interruption.starts_with("@proof_hint") || interruption.starts_with("public") {
                    let start = text.find(interruption).unwrap();
                    let end = text.find(body).unwrap() + body.len();
                    let visible = interruption.contains("public");
                    // Same direct-child shape emitted by the parser.
                    let Some(mizar_artifact::store::CanonicalJson::Array(row)) = &mut target else {
                        unreachable!()
                    };
                    if visible {
                        row[2] = mizar_artifact::store::CanonicalJson::integer(1);
                        landmarks.push(doc7_landmark("VisibleItem", start, end, None, None));
                    } else {
                        row[1] = doc7_range(start, end);
                        landmarks.push(target.take().unwrap());
                    }
                    if interruption.starts_with("@proof_hint") {
                        landmarks.push(doc7_landmark(
                            "Annotation",
                            start,
                            start + "@proof_hint(\"trivial\")".len(),
                            Some(1),
                            None,
                        ));
                    }
                    if visible {
                        let marker = text.find("public").unwrap();
                        landmarks.push(doc7_landmark(
                            "VisibilityMarker",
                            marker,
                            marker + "public".len(),
                            Some(1),
                            None,
                        ));
                    }
                } else if !trailing && !interruption.starts_with(['\n', ':']) {
                    let start = text.find(interruption).unwrap();
                    let kind = if interruption.starts_with('@') {
                        "StandaloneDiagnosticAnnotation"
                    } else if interruption.starts_with("reserve") {
                        "ReserveItem"
                    } else {
                        "ImportItem"
                    };
                    landmarks.push(doc7_landmark(
                        kind,
                        start,
                        start + interruption.len() - 1,
                        None,
                        None,
                    ));
                }
                landmarks.extend(target);
            },
        );
        let result = doc7_attach(&plan);
        assert_eq!(doc7_codes(&result), ["W0400"], "{interruption:?}");
        assert!(result.blocks[0].target.is_none());
        assert!(
            text[result.blocks[0].range.start..result.blocks[0].range.end].contains("retained")
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn doc7_missing_ambiguous_unsupported_and_unverified_targets_choose_none() {
    use mizar_artifact::{store::CanonicalJson as J, verified_artifact::ExportProofStatus};
    for (case, code) in [
        ("identity", "W0401"),
        ("label", "W0401"),
        ("unsupported", "W0401"),
        ("nested", "W0401"),
        ("recovered", "W0403"),
        ("unverified", "W0403"),
        ("absent-status", "W0403"),
        ("ambiguous", "W0402"),
        ("range", "W0402"),
    ] {
        let text = if case == "nested" {
            "import X;\ntheorem Outer: true;\n::: retained\ntheorem T: true;\n"
        } else {
            "import X;\n::: retained\ntheorem T: true;\n"
        };
        let (root, plan, _) = doc7_fixture(
            "doc7",
            text,
            Some(("theorem", "TheoremItem", "theorem T: true;")),
            |artifact, summary, landmarks| {
                let J::Array(row) = &mut landmarks[0] else {
                    unreachable!()
                };
                match case {
                    "identity" => row[4] = J::Null,
                    "label" => summary.exported_labels.clear(),
                    "unsupported" => row[0] = J::string("StatementItem"),
                    "nested" => {
                        row[2] = J::integer(1);
                    }
                    "recovered" => row[3] = J::Bool(true),
                    "unverified" => {
                        artifact.exports[0].proof_status = Some(ExportProofStatus::NotAccepted)
                    }
                    "absent-status" => artifact.exports[0].proof_status = None,
                    "ambiguous" => {
                        let mut other = artifact.exports[0].clone();
                        other.origin_id.push_str("-other");
                        other.fully_qualified_name.push_str("Other");
                        let mut label = summary.exported_labels[0].clone();
                        label.origin_id.push_str("-other");
                        label.owner_fully_qualified_name = other.fully_qualified_name.clone();
                        summary.exported_labels.push(label);
                        let start = text.find("theorem").unwrap();
                        landmarks.push(doc7_landmark(
                            "FunctorDefinition",
                            start,
                            start + "theorem T: true;".len(),
                            None,
                            Some(&other),
                        ));
                        artifact.exports.push(other);
                    }
                    "range" => {
                        artifact.exports[0].source_range.start_byte = 0;
                        artifact.exports[0].source_range.end_byte = 1;
                    }
                    _ => unreachable!(),
                }
                let target = landmarks.remove(0);
                landmarks.insert(
                    0,
                    doc7_landmark("ImportItem", 0, "import X;".len(), None, None),
                );
                if case == "nested" {
                    let start = text.find("theorem Outer").unwrap();
                    landmarks.push(doc7_landmark("TheoremItem", start, text.len(), None, None));
                    landmarks.push(target);
                } else {
                    landmarks.insert(1, target);
                }
            },
        );
        let result = doc7_attach(&plan);
        assert_eq!(doc7_codes(&result), [code], "{case}");
        assert!(result.blocks[0].target.is_none(), "{case}");
        assert_eq!(result.blocks[0].lines.len(), 1);
        assert!(!result.blocks[0].candidates.is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn doc7_composes_unicode_bom_newlines_and_preprocessing_or_warns_with_provenance() {
    use mizar_diagnostics::failure_record::DiagnosticPrimaryLocation;
    use mizar_doc::comments::{CommentTarget, attach_comments};
    let text = "\u{feff}import X;\r\n:: λ preface\r\n::: λ docs\r\ntheorem T: true;\r\n";
    let (root, plan, source) = doc7_fixture(
        "doc7",
        text,
        Some(("theorem", "TheoremItem", "theorem T: true;")),
        |_, _, landmarks| {
            landmarks.insert(
                0,
                doc7_landmark("ImportItem", 0, "import X;".len(), None, None),
            );
        },
    );
    let result = doc7_attach(&plan);
    assert!(result.warnings.is_empty());
    assert!(matches!(
        result.blocks[0].target,
        Some(CommentTarget::Item(_))
    ));
    assert_eq!(
        &source.text[result.blocks[0].range.start..result.blocks[0].range.end],
        "::: λ docs\n"
    );
    let saved = result.input.comment_projection.clone();
    assert_eq!(
        saved,
        doc7_projection(
            text,
            match &saved {
                mizar_artifact::store::CanonicalJson::Object(o) => match &o["landmarks"] {
                    mizar_artifact::store::CanonicalJson::Array(a) => a.clone(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }
        )
    );
    let foreign_source = source;
    std::fs::remove_dir_all(root).unwrap();
    let (root, plan, source) = doc7_fixture(
        "doc7",
        "import X;\n::: kept\ntheorem T: true;\n",
        Some(("theorem", "TheoremItem", "theorem T: true;")),
        |artifact, _, landmarks| {
            artifact.exports[0].source_range.start_byte = 10_000;
            artifact.exports[0].source_range.end_byte = 10_001;
            landmarks.insert(
                0,
                doc7_landmark("ImportItem", 0, "import X;".len(), None, None),
            );
        },
    );
    let result = doc7_attach(&plan);
    assert_eq!(doc7_codes(&result), ["W0404"]);
    assert!(result.blocks[0].target.is_none());
    assert!(
        matches!(result.warnings[0].primary_location(), DiagnosticPrimaryLocation::Documentation { publication_hash, package_id, package_version, lockfile_identity, module_path, language_edition, block_ordinal: 0 } if *publication_hash == plan.manifest.artifact_hash && package_id == &result.module.package_id && package_version == &result.module.package_version && lockfile_identity == &result.module.lockfile_identity && module_path == &result.module.module_path && language_edition == &result.module.language_edition)
    );
    let bound = attach_comments(&plan, result.module, Some(&source)).unwrap();
    assert!(
        matches!(bound.warnings[0].primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range() == mizar_session::SourceRange { source_id: source.source_id, start: bound.blocks[0].range.start, end: bound.blocks[0].range.end })
    );
    let incompatible = attach_comments(&plan, result.module, Some(&foreign_source)).unwrap();
    assert_eq!(incompatible.warnings, result.warnings);
    assert!(incompatible.blocks[0].source_range.is_none());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc7_replay_availability_private_option_and_warning_promotion_preserve_inputs() {
    let (root, mut plan, _) = doc7_fixture(
        "doc7",
        "import X;\n::: retained\n",
        None,
        |_, _, landmarks| {
            landmarks.push(doc7_landmark(
                "ImportItem",
                0,
                "import X;".len(),
                None,
                None,
            ));
        },
    );
    let saved = plan.clone();
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(std::iter::once("src/source.miz".to_owned()))
        .chain(
            plan.manifest
                .manifest
                .modules
                .iter()
                .flat_map(|m| [Some(m.artifact_file.clone()), m.module_summary_file.clone()])
                .flatten(),
        )
        .chain(
            plan.manifest
                .manifest
                .modules
                .iter()
                .flat_map(|m| m.proof_witnesses.iter().map(|w| w.witness_path.clone())),
        )
        .collect::<Vec<_>>();
    let before = paths
        .iter()
        .map(|p| std::fs::read(root.join(p)).unwrap())
        .collect::<Vec<_>>();
    let mut initial = doc7_attach(&plan);
    assert_eq!(doc7_codes(&initial), ["W0400"]);
    assert!(!initial.documentation_failed());
    let blocks = format!("{:?}", initial.blocks);
    let warnings = initial.warnings.clone();
    assert_eq!(blocks, format!("{:?}", doc7_attach(&plan).blocks));
    assert_eq!(initial.warnings, doc7_attach(&plan).warnings);
    // Shared drafts are supplied at the consumer seam; attachment still emits W0400 only.
    use mizar_diagnostics::{
        failure_record::{DiagnosticDraft, DiagnosticDraftInput},
        registry::{DiagnosticCode, DiagnosticRegistry, DiagnosticSeverity},
    };
    let template = &warnings[0];
    let supplied = (405..=411)
        .chain([414])
        .map(|number| {
            let code = DiagnosticCode::from_parts(DiagnosticSeverity::Warning, number).unwrap();
            let descriptor = DiagnosticRegistry::builtin().lookup(code).unwrap();
            let (primary_location, details) = if number == 414 {
                use mizar_diagnostics::failure_record::{
                    DiagnosticDetailValue::{List, String as Text},
                    DiagnosticDetails, DiagnosticPrimaryLocation,
                };
                let DiagnosticPrimaryLocation::Documentation {
                    publication_hash,
                    package_id,
                    package_version,
                    lockfile_identity,
                    module_path,
                    language_edition,
                    ..
                } = template.primary_location()
                else {
                    panic!("unmapped attachment fixture retains provenance")
                };
                let module = List(vec![
                    Text(package_id.clone()),
                    List(package_version.iter().cloned().map(Text).collect()),
                    List(lockfile_identity.iter().cloned().map(Text).collect()),
                    Text(module_path.clone()),
                    Text(language_edition.clone()),
                ]);
                let subject = List(vec![
                    Text(publication_hash.to_lower_hex()),
                    module,
                    List(vec![Text("module".into())]),
                    Text("module_page".into()),
                    List(vec![]),
                ]);
                let location = DiagnosticPrimaryLocation::DocumentationScope {
                    publication_hash: *publication_hash,
                    package_id: package_id.clone(),
                    package_version: package_version.clone(),
                    lockfile_identity: lockfile_identity.clone(),
                    module_path: module_path.clone(),
                    language_edition: language_edition.clone(),
                };
                let details = DiagnosticDetails::from_entries([
                    ("documentation.link.subject", subject),
                    ("documentation.link.reference", List(vec![])),
                    ("documentation.link.section_version", List(vec![])),
                    ("documentation.link.candidates", List(vec![])),
                    (
                        "documentation.link.causes",
                        List(vec![List(vec![
                            Text("page_unavailable".into()),
                            List(vec![]),
                        ])]),
                    ),
                    ("documentation.link.routes", List(vec![])),
                    ("documentation.link.citation_coverage", List(vec![])),
                ])
                .unwrap();
                (location, details)
            } else {
                (
                    template.primary_location().clone(),
                    template.details().clone(),
                )
            };
            DiagnosticDraft::new(DiagnosticDraftInput {
                source_snapshot: template.source_snapshot(),
                code,
                phase: template.phase(),
                category: template.category(),
                stable_detail_key: descriptor.semantic_name.into(),
                message: "supplied documentation warning".into(),
                primary_location,
                secondary_spans: template.secondary_spans().to_vec(),
                notes: template.notes().to_vec(),
                details,
                fixes: vec![],
                explanation: None,
            })
            .unwrap()
        })
        .collect::<Vec<_>>();
    initial.warnings = supplied.clone();
    assert!(!initial.documentation_failed());
    drop(initial);
    plan.profile.include_private_docs = true;
    assert_eq!(blocks, format!("{:?}", doc7_attach(&plan).blocks));
    assert_eq!(warnings, doc7_attach(&plan).warnings);
    plan.profile.fail_on_doc_warnings = true;
    assert!(doc7_attach(&plan).documentation_failed());
    let mut promoted = doc7_attach(&plan);
    promoted.warnings = supplied.clone();
    assert!(promoted.documentation_failed());
    assert_eq!(promoted.warnings, supplied);
    assert_eq!(
        plan.profile.fail_on_extraction_warnings,
        saved.profile.fail_on_extraction_warnings
    );
    assert_eq!(blocks, format!("{:?}", promoted.blocks));
    for warning in &promoted.warnings {
        let descriptor = DiagnosticRegistry::builtin()
            .lookup(warning.code())
            .unwrap();
        assert_eq!(descriptor.default_severity, DiagnosticSeverity::Warning);
    }
    drop(promoted);
    assert_eq!(plan.index, saved.index);
    assert_eq!(
        before,
        paths
            .iter()
            .map(|p| std::fs::read(root.join(p)).unwrap())
            .collect::<Vec<_>>()
    );
    let absent = plan
        .index
        .modules
        .keys()
        .find(|m| m.module_path == "module_1")
        .unwrap();
    let unavailable = mizar_doc::comments::attach_comments(&plan, absent, None).unwrap();
    assert!(!unavailable.available());
    assert!(unavailable.blocks.is_empty());
    std::fs::remove_dir_all(root).unwrap();
    let (root, plan, _) = doc7_fixture("doc7", "", None, |_, _, _| {});
    let empty = doc7_attach(&plan);
    assert!(empty.available());
    assert!(empty.blocks.is_empty());
    assert!(empty.warnings.is_empty());
    std::fs::remove_dir_all(root).unwrap();

    // Identical origin/FQN/label text in distinct owning packages is not one item.
    let text = "import X;\n::: same label\ntheorem T: true;\n";
    let target = Some(("theorem", "TheoremItem", "theorem T: true;"));
    let (left, lp, _) = doc7_fixture("doc7-left", text, target, |_, _, rows| {
        rows.insert(
            0,
            doc7_landmark("ImportItem", 0, "import X;".len(), None, None),
        );
    });
    let (right, rp, _) = doc7_fixture("doc7-right", text, target, |_, _, rows| {
        rows.insert(
            0,
            doc7_landmark("ImportItem", 0, "import X;".len(), None, None),
        );
    });
    let la = mizar_doc::artifact_reader::read_published_artifacts(&left, lp.manifest.artifact_hash)
        .unwrap()
        .1;
    let ra =
        mizar_doc::artifact_reader::read_published_artifacts(&right, rp.manifest.artifact_hash)
            .unwrap()
            .1;
    let (registry, request_id, snapshot, workspace) = doc_build_registry(&[
        (&left, &lp.manifest.manifest, &la),
        (&right, &rp.manifest.manifest, &ra),
    ]);
    let mut request = mizar_doc::doc_build::DocBuildRequest {
        profile: lp.profile,
        publications: vec![lp.request.clone(), rp.request.clone()],
    };
    let plans = mizar_doc::doc_build::build_doc_plans(
        &registry,
        request_id,
        snapshot.id,
        &workspace,
        &request,
    )
    .unwrap();
    request.publications.reverse();
    let reversed = mizar_doc::doc_build::build_doc_plans(
        &registry,
        request_id,
        snapshot.id,
        &workspace,
        &request,
    )
    .unwrap();
    assert_eq!(plans, reversed);
    let (first, second) = (doc7_attach(&plans[0]), doc7_attach(&plans[1]));
    assert_ne!(first.module, second.module);
    assert_eq!(
        first.input.exports[0].origin_id,
        second.input.exports[0].origin_id
    );
    assert_eq!(
        first.input.exports[0].fully_qualified_name,
        second.input.exports[0].fully_qualified_name
    );
    for (plan, replay) in plans.iter().zip(&reversed) {
        let result = doc7_attach(plan);
        assert!(
            matches!(result.blocks[0].target, Some(mizar_doc::comments::CommentTarget::Item(export)) if std::ptr::eq(export, &result.input.exports[0]))
        );
        assert_eq!(
            format!("{:?}", result.blocks),
            format!("{:?}", doc7_attach(replay).blocks)
        );
        assert_eq!(result.warnings, doc7_attach(replay).warnings);
    }
    std::fs::remove_dir_all(left).unwrap();
    std::fs::remove_dir_all(right).unwrap();
}

fn doc8_fixture(
    markdown: &str,
) -> (
    PathBuf,
    mizar_doc::doc_build::DocBuildPlan,
    mizar_session::LoadedSource,
) {
    let source = markdown
        .lines()
        .map(|line| format!("::: {line}\n"))
        .collect::<String>();
    doc7_fixture("doc8", &source, None, |_, _, _| {})
}

fn doc8_codes(warnings: &[mizar_diagnostics::failure_record::DiagnosticDraft]) -> Vec<String> {
    warnings
        .iter()
        .map(|warning| warning.code().to_string())
        .collect()
}

#[test]
fn doc8_paragraph_frontiers_and_literal_markers() {
    use mizar_doc::markdown::parse_comments;
    let markdown = "@param a\n@param b\n@returns\n@requires\n@see\n\n- @param tight\n  - @see nested\n\n- @since loose\n\n  @ensures prose\n\n> @deprecated v message\n>\n> @returns **\n\n# @param heading\n\n    @param indented\n\n```\n@param fenced\n```\n\n<div>\n@param html\n</div>\n\n[@param]: /url\n\n\\@param escape\n\n&#64;param entity\n\n`@param` code\n\n*@param* emphasis\n\n[@param](/url) link\n\n@PARAM uppercase\n\n@param, punctuation\n\n@param\u{a0}unicode\n\n@unknown untouched\n";
    let (root, plan, _) = doc8_fixture(markdown);
    let attachments = doc7_attach(&plan);
    let parsed = parse_comments(&attachments, &[]);
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    let block = &parsed.blocks[0];
    assert_eq!(block.text, markdown);
    assert_eq!(
        block
            .fields
            .iter()
            .map(|field| &block.text[field.marker.clone()])
            .collect::<Vec<_>>(),
        [
            "@param",
            "@param",
            "@see",
            "@since",
            "@ensures",
            "@deprecated",
            "@returns"
        ]
    );
    let first = &block.fields[0];
    assert_eq!(&block.text[first.slot.clone().unwrap()], "a");
    assert_eq!(
        &block.text[first.payload.clone()],
        " a\n@param b\n@returns\n@requires\n@see"
    );
    assert_eq!(
        first
            .body
            .iter()
            .map(|r| &block.text[r.clone()])
            .collect::<String>(),
        "@param b\n@returns\n@requires\n@see"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc8_raw_slots_breaks_and_required_bodies() {
    use mizar_doc::markdown::parse_comments;
    let markdown = "@param\n`a&amp;`  explanation  \ncontinued\n\n@see\n[opaque](ref)\n\n@since \"v raw\n\n@deprecated v\nmessage\n\n@returns \u{a0}\n\n@requires **\n\n@ensures &amp;\n\n@param x\u{a0}y\n";
    let (root, plan, _) = doc8_fixture(markdown);
    let attachments = doc7_attach(&plan);
    let parsed = parse_comments(&attachments, &[]);
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    let block = &parsed.blocks[0];
    assert_eq!(
        block
            .fields
            .iter()
            .map(|f| f.slot.as_ref().map(|r| &block.text[r.clone()]))
            .collect::<Vec<_>>(),
        [
            Some("`a&amp;`"),
            Some("[opaque](ref)"),
            Some("\"v"),
            Some("v"),
            None,
            None,
            None,
            Some("x\u{a0}y")
        ]
    );
    assert_eq!(
        block.fields[0]
            .body
            .iter()
            .map(|r| &block.text[r.clone()])
            .collect::<String>(),
        "explanation  \ncontinued"
    );
    assert_eq!(
        &block.text[block.fields[0].payload.clone()],
        "\n`a&amp;`  explanation  \ncontinued"
    );
    assert_eq!(
        block.fields[3]
            .body
            .iter()
            .map(|r| &block.text[r.clone()])
            .collect::<String>(),
        "message"
    );
    std::fs::remove_dir_all(root).unwrap();

    let (root, plan, _) = doc8_fixture(
        "@param\n\n@see\n\n@since\n\n@deprecated\n\n@returns \t\n\n@requires\n\n@ensures\n",
    );
    let attachments = doc7_attach(&plan);
    let parsed = parse_comments(&attachments, &[]);
    assert_eq!(
        doc8_codes(&parsed.warnings),
        [
            "W0405", "W0405", "W0405", "W0405", "W0406", "W0406", "W0406", "W0406"
        ]
    );
    use mizar_diagnostics::failure_record::DiagnosticDetailValue as V;
    assert_eq!(
        parsed
            .warnings
            .iter()
            .map(
                |warning| match &warning.details().entries()["documentation.subreason"] {
                    V::String(s) => s.as_str(),
                    _ => panic!("subreason must be a string"),
                }
            )
            .collect::<Vec<_>>(),
        [
            "name",
            "reference",
            "version",
            "version",
            "deprecated",
            "returns",
            "requires",
            "ensures"
        ]
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc8_exact_duplicates_span_blocks_and_keep_all_fields() {
    use mizar_doc::markdown::parse_comments;
    let markdown = "@param a first\n\n@param a second\n\n@param A distinct\n\n@param a&amp; distinct\n\n@param a& distinct\n\n@returns first\n\n@returns second\n\n@since v1\n\n@since v2\n\n@deprecated v1 first\n\n@deprecated v2 second\n\n@requires same\n\n@requires same\n\n@requires  same\n\n@ensures same\n\n@ensures same \n\n@ensures same\n\n@see ref\n\n@see ref\n\n@see REF\n";
    let (root, plan, _) = doc8_fixture(markdown);
    let attachments = doc7_attach(&plan);
    let parsed = parse_comments(&attachments, &[]);
    assert_eq!(parsed.blocks[0].fields.len(), 20);
    assert_eq!(doc8_codes(&parsed.warnings), vec!["W0407"; 7]);
    assert_eq!(parsed.blocks[0].text, markdown);
    std::fs::remove_dir_all(root).unwrap();

    let text = "::: @param a first\n\n::: @param a second\nimport X;\n::: @param a item\ntheorem T: true;\n";
    let (root, plan, _) = doc7_fixture(
        "doc8",
        text,
        Some(("theorem", "TheoremItem", "theorem T: true;")),
        |_, _, landmarks| {
            let start = text.find("import X;").unwrap();
            landmarks.insert(
                0,
                doc7_landmark("ImportItem", start, start + "import X;".len(), None, None),
            );
        },
    );
    let attachments = doc7_attach(&plan);
    assert!(attachments.warnings.is_empty());
    let parsed = parse_comments(&attachments, &[]);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(doc8_codes(&parsed.warnings), ["W0407"]);
    assert_ne!(attachments.blocks[1].target, attachments.blocks[2].target);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc8_metadata_is_authoritative_complete_and_target_specific() {
    use mizar_doc::{
        comments::CommentTarget,
        markdown::{TargetMetadata, parse_comments},
    };
    let text = "import X;\n::: @param absentλ body\n:::\n::: @returns value\ntheorem T: true;\n";
    let (root, plan, source) = doc7_fixture(
        "doc8",
        text,
        Some(("theorem", "TheoremItem", "theorem T: true;")),
        |artifact, _, landmarks| {
            artifact.exports[0].rendered_signature = "signature(absentλ) returns result".into();
            landmarks.insert(
                0,
                doc7_landmark("ImportItem", 0, "import X;".len(), None, None),
            );
        },
    );
    let unbound = doc7_attach(&plan);
    let attachments =
        mizar_doc::comments::attach_comments(&plan, unbound.module, Some(&source)).unwrap();
    let item = attachments.blocks[0].target.unwrap();
    assert!(matches!(item, CommentTarget::Item(_)));
    assert!(parse_comments(&attachments, &[]).warnings.is_empty());
    for (parameters, complete, returns, target, expected) in [
        (None, true, None, item, 0),
        (Some(&[][..]), false, None, item, 0),
        (Some(&["present"][..]), false, Some(true), item, 0),
        (Some(&["absentλ"][..]), true, Some(true), item, 0),
        (Some(&["Absentλ"][..]), true, None, item, 1),
        (Some(&[][..]), true, Some(false), item, 2),
        (Some(&[][..]), true, Some(false), CommentTarget::Module, 0),
    ] {
        let metadata = [TargetMetadata {
            target,
            parameters,
            parameters_complete: complete,
            has_return: returns,
        }];
        let parsed = parse_comments(&attachments, &metadata);
        assert_eq!(doc8_codes(&parsed.warnings), vec!["W0408"; expected]);
        if expected > 0 {
            use mizar_diagnostics::failure_record::{
                DiagnosticDetailValue as V, DiagnosticPrimaryLocation,
            };
            let start = text.find("absentλ").unwrap();
            assert!(
                matches!(parsed.warnings[0].primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range() == mizar_session::SourceRange { source_id: source.source_id, start, end: start + "absentλ".len() })
            );
            assert_eq!(
                parsed.warnings[0].details().entries()["documentation.subreason"],
                V::String("parameter_absent".into())
            );
            if expected == 2 {
                let start = text.find("@returns").unwrap();
                assert!(
                    matches!(parsed.warnings[1].primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range() == mizar_session::SourceRange { source_id: source.source_id, start, end: start + "@returns".len() })
                );
                assert_eq!(
                    parsed.warnings[1].details().entries()["documentation.subreason"],
                    V::String("no_return".into())
                );
            }
        }
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc8_real_parser_diagnostics_replay_cli_and_profile_leave_inputs_unchanged() {
    use mizar_diagnostics::{
        aggregator::BuildDiagnosticIndex,
        failure_record::PipelinePhase,
        render::{
            DiagnosticRenderInput, DiagnosticSourceContext, RenderOptions, render_diagnostics,
        },
        sink::{DiagnosticProducerScope, DiagnosticSink},
    };
    use mizar_doc::markdown::parse_comments;
    struct PortableContext;
    impl DiagnosticSourceContext for PortableContext {
        fn path_for(&self, _: mizar_session::SourceId) -> Option<&str> {
            None
        }
        fn source_key_for(&self, _: mizar_session::SourceId) -> String {
            "portable".into()
        }
        fn line_text(&self, _: mizar_session::SourceId, _: u32) -> Option<&str> {
            None
        }
        fn line_column(
            &self,
            _: mizar_session::SourceRange,
        ) -> Option<mizar_session::LineColumnRange> {
            None
        }
    }
    let (root, mut plan, _) = doc8_fixture("@param\n\n@returns\n\n$unclosed\n");
    let saved = plan.clone();
    let paths = std::iter::once("artifact-manifest.json".to_owned())
        .chain(std::iter::once("src/source.miz".to_owned()))
        .chain(
            plan.manifest
                .manifest
                .modules
                .iter()
                .flat_map(|m| [Some(m.artifact_file.clone()), m.module_summary_file.clone()])
                .flatten(),
        )
        .collect::<Vec<_>>();
    let bytes = paths
        .iter()
        .map(|p| std::fs::read(root.join(p)).unwrap())
        .collect::<Vec<_>>();
    let attachments = doc7_attach(&plan);
    let raw = format!("{:?}", attachments.blocks);
    let parsed = parse_comments(&attachments, &[]);
    assert_eq!(doc8_codes(&parsed.warnings), ["W0405", "W0406", "W0409"]);
    assert!(!parsed.documentation_failed());
    use mizar_diagnostics::failure_record::DiagnosticDetailValue as V;
    for (warning, (start, end, subreason)) in
        parsed
            .warnings
            .iter()
            .zip([(0, 6, "name"), (8, 16, "returns"), (18, 19, "inline")])
    {
        let details = warning.details().entries();
        let V::List(occurrence) = &details["documentation.occurrence"] else {
            panic!("occurrence must be a list")
        };
        assert_eq!(occurrence.len(), 6);
        assert_eq!(occurrence[2], V::List(vec![V::String("module".into())]));
        assert_eq!(occurrence[3], V::String("0".into()));
        assert_eq!(occurrence[4], V::String(warning.stable_detail_key().into()));
        assert_eq!(
            occurrence[5],
            V::List(vec![
                V::String(start.to_string()),
                V::String(end.to_string())
            ])
        );
        assert_eq!(
            details["documentation.subreason"],
            V::String(subreason.into())
        );
    }
    assert_eq!(
        parsed.warnings[0].details().entries()["documentation.raw"],
        V::List(vec![
            V::String("@param".into()),
            V::String(String::new()),
            V::List(vec![])
        ])
    );
    assert_eq!(
        parsed.warnings[2].details().entries()["documentation.raw"],
        V::List(vec![])
    );
    assert_eq!(parsed.warnings, parse_comments(&attachments, &[]).warnings);
    let drafts = parsed.warnings.clone();
    let snapshot = drafts[0].source_snapshot();
    let mut sink = DiagnosticSink::new(DiagnosticProducerScope::new(
        PipelinePhase::Documentation,
        snapshot,
        "doc8-parser",
    ));
    for warning in drafts.iter().cloned() {
        sink.emit(warning).unwrap();
    }
    let index = BuildDiagnosticIndex::from_batches(snapshot, vec![sink.into_batch()]).unwrap();
    let mut reversed = DiagnosticSink::new(DiagnosticProducerScope::new(
        PipelinePhase::Documentation,
        snapshot,
        "doc8-parser",
    ));
    for warning in drafts.iter().rev().cloned() {
        reversed.emit(warning).unwrap();
    }
    let replay = BuildDiagnosticIndex::from_batches(snapshot, vec![reversed.into_batch()]).unwrap();
    assert_eq!(index.records(), replay.records());
    assert_eq!(index.len(), 3);
    let output = render_diagnostics(DiagnosticRenderInput::new(
        index.records(),
        &PortableContext,
        RenderOptions::plain(),
    ));
    for code in ["W0405", "W0406", "W0409"] {
        assert!(output.contains(code), "{output}");
    }
    assert!(output.contains("doc8"), "{output}");
    drop(parsed);
    drop(attachments);
    plan.profile.include_private_docs = true;
    plan.profile.fail_on_doc_warnings = true;
    let promoted = doc7_attach(&plan);
    let parsed = parse_comments(&promoted, &[]);
    assert!(parsed.documentation_failed());
    assert_eq!(parsed.warnings, drafts);
    assert_eq!(format!("{:?}", promoted.blocks), raw);
    assert_eq!(plan.index, saved.index);
    assert_eq!(
        bytes,
        paths
            .iter()
            .map(|p| std::fs::read(root.join(p)).unwrap())
            .collect::<Vec<_>>()
    );
    let absent = plan
        .index
        .modules
        .keys()
        .find(|m| m.module_path == "module_1")
        .unwrap();
    let unavailable = mizar_doc::comments::attach_comments(&plan, absent, None).unwrap();
    let unavailable = parse_comments(&unavailable, &[]);
    assert!(!unavailable.available());
    assert!(unavailable.blocks.is_empty());
    assert!(unavailable.warnings.is_empty());
    std::fs::remove_dir_all(root).unwrap();
    let (root, plan, _) = doc8_fixture("");
    let empty = doc7_attach(&plan);
    let empty = parse_comments(&empty, &[]);
    assert!(empty.available());
    assert!(empty.blocks.is_empty());
    assert!(empty.warnings.is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[path = "doc8_math.rs"]
mod doc8_math;

#[test]
fn doc8_production_parser_disables_optional_commonmark_extensions() {
    let (root, plan, _) = doc8_fixture(
        "~~literal~~\n\n| a | b |\n| - | - |\n| x | y |\n\n- [x] literal\n\n[^note]: ordinary\n\n[^note]\n\n# heading {#id}\n\n---\ntitle: ordinary\n---\n",
    );
    let attachments = doc7_attach(&plan);
    let parsed = mizar_doc::markdown::parse_comments(&attachments, &[]);
    let events = format!("{:?}", parsed.blocks[0].events);
    let block = &parsed.blocks[0];
    let text = block
        .events
        .iter()
        .filter(|(event, _)| format!("{event:?}").starts_with("Text("))
        .map(|(_, range)| &block.text[range.clone()])
        .collect::<String>();
    assert!(text.contains("~~literal~~"));
    assert!(!events.contains("Strikethrough"));
    assert!(!events.contains("Table"));
    assert!(!events.contains("TaskListMarker"));
    assert!(!events.contains("FootnoteDefinition"));
    assert!(!events.contains("FootnoteReference"));
    assert!(!events.contains("MetadataBlock"));
    assert!(!events.contains("Some(\"id\")"));
    assert!(parsed.warnings.is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn doc8_tight_paragraphs_preserve_raw_trailing_whitespace_duplicate_keys() {
    let (root, plan, _) = doc8_fixture(
        "- @requires x  \n- @requires x\n- @requires x  \n- @see ref\n  continued\t \n- @see ref\n  continued\n",
    );
    let attachments = doc7_attach(&plan);
    let parsed = mizar_doc::markdown::parse_comments(&attachments, &[]);
    let block = &parsed.blocks[0];
    assert_eq!(
        block
            .fields
            .iter()
            .map(|field| &block.text[field.payload.clone()])
            .collect::<Vec<_>>(),
        [
            " x  ",
            " x",
            " x  ",
            " ref\n  continued\t ",
            " ref\n  continued"
        ]
    );
    assert_eq!(doc8_codes(&parsed.warnings), ["W0407"]);
    assert_eq!(
        block.fields[0]
            .body
            .iter()
            .map(|range| &block.text[range.clone()])
            .collect::<String>(),
        "x  "
    );
    std::fs::remove_dir_all(root).unwrap();
}

mod doc10_authenticated {
    use super::*;
    use mizar_artifact::{
        direct_by::{
            DirectByEndpoint, DirectByProjection, DirectByTarget, project_frontend_direct_by,
        },
        manifest::{ArtifactManifest, PackageIdentity, write_manifest_file},
        module_summary::{ModuleSummary, ModuleSummaryIdentity, module_summary_json},
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{PublishedArtifactPath, artifact_hash_domain, write_published_artifact},
        verified_artifact::VerifiedArtifact,
    };
    use mizar_doc::doc_build::*;
    use mizar_frontend::{
        lexical_env::{
            FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
            ResolvedImport, ResolvedImportEntry, ResolvedImports,
        },
        orchestration::Frontend,
        parsing::MizarParserSeam,
        source::{FrontendSourceLoader, SourceUnitRequest},
    };
    use mizar_resolve::{
        imports::{ImportPathCandidate, ImportPathResolver, PublishedImportView},
        module_index::*,
        module_summary_reuse::{ModuleSummaryReuse, ModuleSummaryReuseRequest},
        resolved_ast::ModuleId,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, Hash, InMemorySessionIdAllocator, ModulePath, PackageId,
        SnapshotInput, SnapshotRegistry, SourceAnchor, SourceInput, SourceOriginInput,
        SourceVersion, ToolchainInfo, WorkspaceRoot, normalize_path,
    };

    struct Publication {
        root: PathBuf,
        manifest: ArtifactManifest,
        artifacts: Vec<VerifiedArtifact>,
        summaries: Vec<ModuleSummary>,
        hash: Hash,
        frontend: Vec<mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst>>,
        without_comment_projection: bool,
    }

    impl Publication {
        fn new(package: &str, texts: [&str; 2]) -> Self {
            let (root, mut manifest, mut artifacts, mut summaries, hash) =
                doc_build_summary_fixture(package, true, false);
            for (index, (artifact, summary)) in artifacts.iter_mut().zip(&mut summaries).enumerate()
            {
                let path = format!("src/module_{index}.miz");
                std::fs::write(root.join(&path), texts[index]).unwrap();
                artifact.source_file = path.clone();
                artifact.source_hash = mizar_session::hash_text(texts[index]);
                summary.source_hash = artifact.source_hash;
                summary.lexical_summary.schema_version = "mizar-resolve/exported-lexical/v1".into();
                summary.lexical_summary.fingerprint =
                    Some(mizar_session::hash_text("empty exported lexical surface"));
                summary.refresh_interface_hash().unwrap();
                manifest.modules[index].source_file = path;
                manifest.modules[index].source_hash = artifact.source_hash;
            }
            let mut publication = Self {
                root,
                manifest,
                artifacts,
                summaries,
                hash,
                frontend: Vec::new(),
                without_comment_projection: false,
            };
            publication.publish();
            publication
        }

        fn publish(&mut self) {
            use mizar_artifact::module_summary::MODULE_SUMMARY_SCHEMA_FAMILY;
            use mizar_artifact::{
                comment_projection::*,
                verified_artifact::{VERIFIED_ARTIFACT_SCHEMA_FAMILY, verified_artifact_json},
            };
            for (entry, artifact) in self.manifest.modules.iter_mut().zip(&mut self.artifacts) {
                entry.module = artifact.module.clone();
                entry.source_file = artifact.source_file.clone();
                entry.source_hash = artifact.source_hash;
                let text = std::fs::read_to_string(self.root.join(&artifact.source_file)).unwrap();
                let frontend = self.frontend.iter().find(|frontend| {
                    frontend.source.module_path.as_str() == artifact.module.module_path
                        && frontend.source.source_hash == artifact.source_hash
                });
                // Previously captured originals also cover sources without documentation comments.
                let captured = (text.contains(":::")
                    || artifact.provenance.captured_source.is_some())
                    && frontend.is_some();
                if captured {
                    let source = &frontend.unwrap().source;
                    artifact.schema_version = mizar_artifact::store::SchemaVersion::new(1, 2);
                    artifact.provenance.captured_source =
                        Some((source.source_id, source.origin.clone(), source.source_hash));
                }
                artifact.refresh_hashes().unwrap();
                let commented = captured && !self.without_comment_projection;
                let (json, family, version, excluded, interface, implementation) = if commented {
                    let value = CommentedArtifact {
                        artifact: artifact.clone(),
                        comments: doc7_projection(&text, vec![]),
                    };
                    (
                        commented_artifact_json(&value).unwrap(),
                        COMMENTED_ARTIFACT_SCHEMA_FAMILY,
                        COMMENTED_ARTIFACT_SCHEMA_VERSION,
                        artifact_hash_excluded_paths(),
                        value.compute_interface_hash().unwrap(),
                        value.compute_implementation_hash().unwrap(),
                    )
                } else {
                    (
                        if artifact.schema_version
                            == mizar_artifact::store::SchemaVersion::new(2, 0)
                        {
                            mizar_artifact::verified_artifact::builtin_verified_artifact_json(
                                artifact,
                            )
                            .unwrap()
                        } else {
                            verified_artifact_json(artifact).unwrap()
                        },
                        VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                        artifact.schema_version,
                        mizar_artifact::verified_artifact::artifact_hash_excluded_paths(),
                        artifact.interface_hash,
                        artifact.implementation_hash,
                    )
                };
                let write = write_published_artifact(
                    &self.root,
                    &PublishedArtifactPath::new(&entry.artifact_file).unwrap(),
                    &json,
                    &artifact_hash_domain(family, version),
                    &excluded,
                )
                .unwrap();
                for (reference, digest) in [
                    (&mut entry.artifact_hash, write.artifact_hash),
                    (&mut entry.interface_hash, interface),
                    (&mut entry.implementation_hash, implementation),
                ] {
                    reference.schema_family = family.into();
                    reference.schema_version = version;
                    reference.digest = digest;
                }
            }
            for (entry, summary) in self.manifest.modules.iter_mut().zip(&self.summaries) {
                let path = PublishedArtifactPath::new(format!(
                    "summaries/{}.json",
                    summary.module.module_path
                ))
                .unwrap();
                let write = write_published_artifact(
                    &self.root,
                    &path,
                    &module_summary_json(summary).unwrap(),
                    &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version),
                    &[],
                )
                .unwrap();
                entry.module_summary_file = Some(path.as_str().into());
                entry.module_summary_hash = Some(ArtifactHashRef::new(
                    ArtifactHashClass::Artifact,
                    MODULE_SUMMARY_SCHEMA_FAMILY,
                    summary.schema_version,
                    write.artifact_hash,
                ));
                entry.module_summary_interface_hash = Some(ArtifactHashRef::new(
                    ArtifactHashClass::Interface,
                    MODULE_SUMMARY_SCHEMA_FAMILY,
                    summary.schema_version,
                    summary.interface_hash,
                ));
            }
            self.hash = write_manifest_file(&self.root, &self.manifest)
                .unwrap()
                .artifact_hash;
        }
    }

    impl Drop for Publication {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    struct Producer<'a> {
        index: WorkspaceStubModuleIndexProvider,
        summaries: &'a [ModuleSummary],
        source: ModuleId,
    }
    impl LexicalSummaryProvider for Producer<'_> {
        fn resolve_imports(
            &self,
            request: &LexicalEnvironmentRequest<'_>,
        ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
            let index = ModuleIndexInput::new(&self.index);
            let mut imports = Vec::new();
            let mut summaries = BTreeMap::new();
            for candidate in ImportPathCandidate::from_frontend_imports(request).unwrap() {
                let resolution = ImportPathResolver::new(index)
                    .resolve(&self.source, std::slice::from_ref(&candidate));
                let Some(binding) = resolution.resolved().first() else {
                    continue;
                };
                let module = IndexedModuleId::new(
                    binding.target().package().clone(),
                    binding.target().path().clone(),
                );
                let summary = self
                    .summaries
                    .iter()
                    .find(|summary| {
                        summary.module.package_id == module.package.as_str()
                            && summary.module.module_path == module.path.as_str()
                    })
                    .unwrap();
                let value = module_summary_json(summary).unwrap();
                let lexical = ModuleSummaryReuse::new(index)
                    .read_lexical_summary(
                        ModuleSummaryReuseRequest::new(
                            &module,
                            SourceAnchor::Range(candidate.range()),
                        ),
                        &value,
                    )
                    .unwrap();
                imports.push(ResolvedImportEntry {
                    stub_ordinal: candidate.ordinal(),
                    stub_span: candidate.range(),
                    import: ResolvedImport {
                        module_id: lexical.module_id.clone(),
                    },
                });
                summaries.insert(lexical.module_id.clone(), lexical);
            }
            Ok(ResolvedImports {
                imports,
                summaries: summaries.into_values().collect(),
                diagnostics: Vec::new(),
            })
        }
    }

    fn producer_index(publications: &[&Publication]) -> WorkspaceStubModuleIndexProvider {
        use mizar_artifact::module_summary::MODULE_SUMMARY_SCHEMA_FAMILY;
        let packages = publications
            .iter()
            .map(|publication| PackageIndexEntry {
                package_id: PackageId::new(&publication.manifest.package.package_id),
                version: publication
                    .manifest
                    .package
                    .package_version
                    .as_ref()
                    .unwrap()
                    .parse()
                    .unwrap(),
                edition: Edition::new(&publication.manifest.language_edition),
                source: mizar_build::module_index::PackageIndexSource::Workspace {
                    package_root: publication.root.to_string_lossy().into_owned(),
                    source_root: publication.root.join("src").to_string_lossy().into_owned(),
                    manifest_path: "mizar.toml".into(),
                },
                dependencies: Vec::new(),
            })
            .collect();
        let namespaces = publications
            .iter()
            .map(|publication| NamespaceIndexEntry {
                root: NamespaceRoot::PackageName,
                prefix: vec![publication.manifest.package.package_id.clone()],
                package_id: PackageId::new(&publication.manifest.package.package_id),
            })
            .collect();
        let references = publications
            .iter()
            .flat_map(|publication| &publication.summaries)
            .map(|summary| {
                let value = module_summary_json(summary).unwrap();
                DependencyModuleSummaryRef {
                    module: IndexedModuleId::new(
                        PackageId::new(&summary.module.package_id),
                        ModulePath::new(&summary.module.module_path),
                    ),
                    artifact: format!(
                        "{}-{}.summary",
                        summary.module.package_id, summary.module.module_path
                    ),
                    content_hash: artifact_hash_domain(
                        MODULE_SUMMARY_SCHEMA_FAMILY,
                        summary.schema_version,
                    )
                    .hash(&value, &[]),
                }
            })
            .collect::<Vec<_>>();
        let modules = references
            .iter()
            .map(|reference| ModuleIndexEntry {
                module: reference.module.clone(),
                package_id: reference.module.package.clone(),
                module_path: reference.module.path.clone(),
                edition: Edition::new(&publications[0].manifest.language_edition),
                location: ModuleIndexLocation::DependencySummary {
                    artifact: reference.artifact.clone(),
                    content_hash: reference.content_hash,
                },
            })
            .collect();
        WorkspaceStubModuleIndexProvider::new(packages, namespaces, modules, references)
    }

    fn produce(
        publication: &Publication,
        publications: &[&Publication],
        snapshot: mizar_session::BuildSnapshotId,
        ids: &InMemorySessionIdAllocator,
    ) -> (
        Vec<Option<PublishedImportView>>,
        Vec<SourceVersion>,
        Vec<mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst>>,
    ) {
        let summaries = publications
            .iter()
            .flat_map(|publication| publication.summaries.clone())
            .collect::<Vec<_>>();
        let mut views = Vec::new();
        let mut versions = Vec::new();
        let mut frontends = Vec::new();
        for artifact in &publication.artifacts {
            let index = producer_index(publications);
            let source = ModuleId::new(
                PackageId::new(&artifact.module.package_id),
                ModulePath::new(&artifact.module.module_path),
            );
            let output = Frontend::new(
                FrontendSourceLoader::new(DiskSourceLoader::new(&publication.root)),
                Producer {
                    index: index.clone(),
                    summaries: &summaries,
                    source,
                },
                MizarParserSeam,
            )
            .run(
                SourceUnitRequest {
                    snapshot,
                    input: SourceInput {
                        package_id: PackageId::new(&artifact.module.package_id),
                        module_path: ModulePath::new(&artifact.module.module_path),
                        normalized_path: normalize_path(
                            &publication.root,
                            &publication.root.join(&artifact.source_file),
                        )
                        .unwrap(),
                        edition: Edition::new(&artifact.module.language_edition),
                        origin: SourceOriginInput::Disk {
                            path: artifact.source_file.clone().into(),
                        },
                    },
                },
                ids,
            )
            .unwrap();
            versions.push(SourceVersion {
                source_id: output.source.source_id,
                package_id: output.source.package_id.clone(),
                module_path: output.source.module_path.clone(),
                normalized_path: output.source.normalized_path.clone(),
                source_hash: output.source.source_hash,
                edition: output.source.edition.clone(),
                origin: output.source.origin.clone(),
            });
            views.push(
                ImportPathResolver::new(ModuleIndexInput::new(&index)).publish_frontend(
                    &output,
                    &output.source,
                    |module, _| {
                        summaries
                            .iter()
                            .find(|summary| {
                                summary.module.package_id == module.package.as_str()
                                    && summary.module.module_path == module.path.as_str()
                            })
                            .map(|summary| module_summary_json(summary).unwrap())
                    },
                ),
            );
            frontends.push(output);
        }
        (views, versions, frontends)
    }

    fn context(
        publications: &mut [&mut Publication],
    ) -> (
        SnapshotRegistry,
        WorkspaceRoot,
        Vec<DocBuildPlan>,
        Vec<Vec<Option<PublishedImportView>>>,
    ) {
        let ids = InMemorySessionIdAllocator::new();
        let registry = SnapshotRegistry::new();
        let request = ids.next_request_id().unwrap();
        let workspace = WorkspaceRoot::new("authenticated-documentation-inputs");
        let mut input = SnapshotInput {
            workspace_root: workspace.clone(),
            source_versions: Vec::new(),
            dependency_artifacts: Vec::new(),
            lockfile_hash: publications[0].manifest.lockfile_hash.digest,
            toolchain: ToolchainInfo::new(&publications[0].manifest.toolchain),
            verifier_config_hash: publications[0].manifest.verifier_config_hash.digest,
        };
        let (initial, _) = registry.create_snapshot(request, input.clone()).unwrap();
        let mut views = vec![Vec::new(); publications.len()];
        // Dependencies are supplied after their consumers, then published before use.
        for index in (0..publications.len()).rev() {
            let (produced, versions, frontends) = produce(
                publications[index],
                &publications.iter().map(|p| &**p).collect::<Vec<_>>(),
                initial.id,
                &ids,
            );
            input.source_versions.extend(versions);
            let publication = &mut publications[index];
            publication.frontend = frontends;
            for (summary, view) in publication.summaries.iter_mut().zip(&produced) {
                if let Some(view) = view {
                    *summary = view.compose_summary(summary.clone()).unwrap();
                }
            }
            publication.publish();
            views[index] = produced;
        }
        let (snapshot, _) = registry.create_snapshot(request, input).unwrap();
        let request_inputs = DocBuildRequest {
            profile: Phase16Profile {
                render_docs: true,
                extract_code: false,
                fail_on_doc_warnings: false,
                fail_on_extraction_warnings: false,
                include_private_docs: false,
            },
            publications: publications
                .iter()
                .map(|publication| DocPublicationRequest {
                    package: publication.manifest.package.clone(),
                    artifact_root: publication.root.clone(),
                    expected_manifest_hash: publication.hash,
                    output_dir: publication.root.join("out"),
                    source_bundle: None,
                    dependency_indexes: None,
                    import_order: BTreeMap::new(),
                })
                .collect(),
        };
        let plans =
            build_doc_plans(&registry, request, snapshot.id, &workspace, &request_inputs).unwrap();
        (registry, workspace, plans, views)
    }

    fn inputs<'a>(
        publication: &Publication,
        views: &'a [Option<PublishedImportView>],
    ) -> Vec<(ModuleSummaryIdentity, Hash, &'a PublishedImportView)> {
        publication
            .summaries
            .iter()
            .zip(views)
            .filter_map(|(summary, view)| {
                view.as_ref()
                    .map(|view| (summary.module.clone(), publication.hash, view))
            })
            .collect()
    }

    #[test]
    fn doc10_genuine_import_order_routes_and_full_targets_survive_inventory_order() {
        let mut app = Publication::new(
            "app",
            [
                "import other.module_1 as O, dep.module_1 as D, other.module_1 as O;",
                "",
            ],
        );
        let mut dep = Publication::new("dep", ["", ""]);
        let mut other = Publication::new("other", ["", ""]);
        let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep, &mut other]);
        let root = plans
            .iter()
            .find(|plan| plan.request.package == app.manifest.package)
            .unwrap();
        let producers = inputs(&app, &views[0])
            .into_iter()
            .chain(inputs(&dep, &views[1]))
            .chain(inputs(&other, &views[2]))
            .collect::<Vec<_>>();
        let forward = [
            (&dep.manifest.package, dep.hash, dep.root.as_path()),
            (&other.manifest.package, other.hash, other.root.as_path()),
        ];
        let reverse = [forward[1], forward[0], forward[1]];
        for inventory in [&forward[..], &reverse[..]] {
            let result =
                authenticate_doc_imports(&registry, &workspace, root, inventory, &producers)
                    .unwrap();
            assert_eq!(result.closure_coverage(), DocImportCoverage::Complete);
            let source = &app.summaries[0].module;
            let bindings = result
                .bound_imports(source, app.hash)
                .unwrap()
                .collect::<Vec<_>>();
            assert_eq!(
                bindings
                    .iter()
                    .map(|(_, target)| target.unwrap().0.package_id.as_str())
                    .collect::<Vec<_>>(),
                ["other", "dep", "other"]
            );
            assert_eq!(bindings[0].1, bindings[2].1);
            assert_ne!(bindings[0].1, bindings[1].1);
            assert_ne!(bindings[0].0.range(), bindings[2].0.range());
            assert_eq!(result.producer(source, app.hash), views[0][0].as_ref());
            assert_eq!(
                result.exports(&dep.summaries[1].module, dep.hash),
                Some(dep.artifacts[1].exports.as_slice())
            );
        }
        let known = inputs(&app, &views[0])
            .into_iter()
            .chain(inputs(&dep, &views[1]))
            .collect::<Vec<_>>();
        let omitted =
            authenticate_doc_imports(&registry, &workspace, root, &forward[..1], &known).unwrap();
        assert_eq!(
            omitted.coverage(&app.summaries[0].module, app.hash),
            DocImportCoverage::Incomplete
        );
        let targets = omitted
            .bound_imports(&app.summaries[0].module, app.hash)
            .unwrap()
            .map(|(_, target)| target.map(|(identity, _)| identity.package_id.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(targets, [None, Some("dep"), None]);
    }

    #[test]
    fn doc10_complete_empty_is_explicit_and_missing_views_are_unavailable() {
        let mut app = Publication::new("empty", ["", ""]);
        let (registry, workspace, plans, views) = context(&mut [&mut app]);
        let producers = inputs(&app, &views[0]);
        let complete =
            authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &producers).unwrap();
        assert_eq!(complete.closure_coverage(), DocImportCoverage::Complete);
        assert_eq!(
            complete
                .bound_imports(&app.summaries[0].module, app.hash)
                .unwrap()
                .count(),
            0
        );
        let unavailable =
            authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &[]).unwrap();
        assert_eq!(
            unavailable.closure_coverage(),
            DocImportCoverage::Unavailable
        );
        assert_eq!(
            unavailable.coverage(&app.summaries[0].module, app.hash),
            DocImportCoverage::Unavailable
        );
        let partial =
            authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &producers[..1])
                .unwrap();
        assert_eq!(partial.closure_coverage(), DocImportCoverage::Incomplete);
        assert_eq!(
            partial.coverage(&app.summaries[0].module, app.hash),
            DocImportCoverage::Complete
        );
        let mut unresolved = Publication::new("unresolved", ["import .absent;", ""]);
        let (registry, workspace, plans, views) = context(&mut [&mut unresolved]);
        assert!(views[0][0].is_none());
        let known = authenticate_doc_imports(
            &registry,
            &workspace,
            &plans[0],
            &[],
            &inputs(&unresolved, &views[0]),
        )
        .unwrap();
        assert_eq!(
            known.coverage(&unresolved.summaries[0].module, unresolved.hash),
            DocImportCoverage::Unavailable
        );
        assert_eq!(known.closure_coverage(), DocImportCoverage::Incomplete);
        assert!(
            known
                .exports(&unresolved.summaries[0].module, unresolved.hash)
                .is_some()
        );
    }

    #[test]
    fn doc10_omitted_endpoint_retains_occurrences_and_blocks_complete_coverage() {
        let mut app = Publication::new("app", ["import dep.module_1 as D, dep.module_1 as D;", ""]);
        let mut dep = Publication::new("dep", ["", ""]);
        let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
        let root = plans
            .iter()
            .find(|plan| plan.request.package == app.manifest.package)
            .unwrap();
        let producers = inputs(&app, &views[0]);
        let partial =
            authenticate_doc_imports(&registry, &workspace, root, &[], &producers).unwrap();
        let source = &app.summaries[0].module;
        assert_eq!(
            partial.coverage(source, app.hash),
            DocImportCoverage::Incomplete
        );
        assert_eq!(partial.producer(source, app.hash), views[0][0].as_ref());
        assert_eq!(
            partial
                .bound_imports(source, app.hash)
                .unwrap()
                .map(|(_, target)| target)
                .collect::<Vec<_>>(),
            [None, None]
        );
        assert_eq!(partial.summary(source, app.hash), Some(&app.summaries[0]));
        assert_eq!(partial.closure_coverage(), DocImportCoverage::Incomplete);
        let entry = &mut dep.manifest.modules[1];
        entry.module_summary_file = None;
        entry.module_summary_hash = None;
        entry.module_summary_interface_hash = None;
        dep.hash = write_manifest_file(&dep.root, &dep.manifest)
            .unwrap()
            .artifact_hash;
        let missing_summary = authenticate_doc_imports(
            &registry,
            &workspace,
            root,
            &[(&dep.manifest.package, dep.hash, &dep.root)],
            &producers,
        )
        .unwrap();
        assert_eq!(
            missing_summary.coverage(source, app.hash),
            DocImportCoverage::Incomplete
        );
        assert!(
            missing_summary
                .summary(&dep.summaries[1].module, dep.hash)
                .is_none()
        );
        assert!(
            missing_summary
                .bound_imports(source, app.hash)
                .unwrap()
                .all(|(_, target)| target.is_some())
        );

        // Genuine cyclic selections remain bounded even when neither consumed summary is available.
        let mut cyclic = Publication::new("cycle", ["import .module_1;", "import .module_0;"]);
        let (cycle_registry, cycle_workspace, cycle_plans, cycle_views) =
            context(&mut [&mut cyclic]);
        for entry in &mut cyclic.manifest.modules {
            entry.module_summary_file = None;
            entry.module_summary_hash = None;
            entry.module_summary_interface_hash = None;
        }
        cyclic.hash = write_manifest_file(&cyclic.root, &cyclic.manifest)
            .unwrap()
            .artifact_hash;
        let mut selected = cycle_plans[0].request.clone();
        selected.expected_manifest_hash = cyclic.hash;
        let cycle_plan = build_doc_plans(
            &cycle_registry,
            cycle_plans[0].build_request,
            cycle_plans[0].snapshot,
            &cycle_workspace,
            &DocBuildRequest {
                profile: cycle_plans[0].profile.clone(),
                publications: vec![selected],
            },
        )
        .unwrap()
        .remove(0);
        let bounded = authenticate_doc_imports(
            &cycle_registry,
            &cycle_workspace,
            &cycle_plan,
            &[],
            &inputs(&cyclic, &cycle_views[0]),
        )
        .unwrap();
        assert_eq!(bounded.closure_coverage(), DocImportCoverage::Incomplete);
        for (index, summary) in cyclic.summaries.iter().enumerate() {
            assert_eq!(
                bounded.coverage(&summary.module, cyclic.hash),
                DocImportCoverage::Incomplete
            );
            let targets = bounded
                .bound_imports(&summary.module, cyclic.hash)
                .unwrap()
                .collect::<Vec<_>>();
            assert_eq!(targets.len(), 1);
            assert_eq!(
                targets[0].1,
                Some((&cyclic.summaries[1 - index].module, cyclic.hash))
            );
        }
        assert!(!cyclic.root.join("out").exists());

        let mut app = Publication::new("app", ["import middle.module_0 as M;", ""]);
        let mut middle = Publication::new("middle", ["import leaf.module_1 as L; export L;", ""]);
        let mut leaf = Publication::new("leaf", ["", ""]);
        let (registry, workspace, plans, views) = context(&mut [&mut app, &mut middle, &mut leaf]);
        let root = plans
            .iter()
            .find(|plan| plan.request.package == app.manifest.package)
            .unwrap();
        let source = &app.summaries[0].module;
        assert_eq!(middle.summaries[0].dependency_interfaces.len(), 1);
        assert_eq!(middle.summaries[0].reexports.len(), 1);
        let producers = inputs(&app, &views[0])
            .into_iter()
            .chain(inputs(&middle, &views[1]))
            .chain(inputs(&leaf, &views[2]))
            .collect::<Vec<_>>();
        let inventory = [
            (&middle.manifest.package, middle.hash, middle.root.as_path()),
            (&leaf.manifest.package, leaf.hash, leaf.root.as_path()),
        ];
        let complete =
            authenticate_doc_imports(&registry, &workspace, root, &inventory, &producers).unwrap();
        assert_eq!(complete.closure_coverage(), DocImportCoverage::Complete);
        let known = inputs(&app, &views[0])
            .into_iter()
            .chain(inputs(&middle, &views[1]))
            .collect::<Vec<_>>();
        let omitted =
            authenticate_doc_imports(&registry, &workspace, root, &inventory[..1], &known).unwrap();
        assert_eq!(omitted.closure_coverage(), DocImportCoverage::Incomplete);
        assert_eq!(
            omitted.coverage(source, app.hash),
            DocImportCoverage::Incomplete
        );
        assert_eq!(
            omitted.coverage(&middle.summaries[0].module, middle.hash),
            DocImportCoverage::Incomplete
        );
        let direct = omitted
            .bound_imports(source, app.hash)
            .unwrap()
            .collect::<Vec<_>>();
        assert_eq!(direct.len(), 1);
        assert_eq!(
            direct[0].1,
            Some((&middle.summaries[0].module, middle.hash))
        );
        assert_eq!(
            omitted.summary(&middle.summaries[0].module, middle.hash),
            Some(&middle.summaries[0])
        );

        // A newly valid publication cannot replace the summary captured by the producer.
        leaf.summaries[1].lexical_summary.fingerprint =
            Some(mizar_session::hash_text("changed genuine target interface"));
        leaf.summaries[1].refresh_interface_hash().unwrap();
        leaf.publish();
        let (_, validated) = read_published_module_summary_index(&leaf.root, leaf.hash).unwrap();
        assert_eq!(
            validated[&leaf.summaries[1].module].as_ref(),
            Some(&leaf.summaries[1])
        );
        assert_ne!(
            views[1][0].as_ref().unwrap().summaries()[0],
            leaf.summaries[1]
        );
        let producers = inputs(&app, &views[0])
            .into_iter()
            .chain(inputs(&middle, &views[1]))
            .chain(inputs(&leaf, &views[2]))
            .collect::<Vec<_>>();
        assert!(matches!(
            authenticate_doc_imports(
                &registry,
                &workspace,
                root,
                &[
                    (&middle.manifest.package, middle.hash, &middle.root),
                    (&leaf.manifest.package, leaf.hash, &leaf.root)
                ],
                &producers
            ),
            Err(DocBuildError::Binding(_))
        ));
    }

    #[test]
    fn doc10_duplicate_full_publications_and_wrong_producer_bindings_refuse() {
        let mut app = Publication::new("app", ["", ""]);
        let (registry, workspace, plans, views) = context(&mut [&mut app]);
        let producers = inputs(&app, &views[0]);
        for mutation in 0..3 {
            let mut bad = producers.clone();
            match mutation {
                0 => bad[0].0.package_id = "other".into(),
                1 => bad[0].1 = mizar_session::hash_text("wrong publication"),
                _ => bad[0].2 = producers[1].2,
            }
            assert!(matches!(
                authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &bad),
                Err(DocBuildError::Binding(_))
            ));
        }
        let mut wrong_package: PackageIdentity = app.manifest.package.clone();
        wrong_package.package_id = "other".into();
        assert!(matches!(
            authenticate_doc_imports(
                &registry,
                &workspace,
                &plans[0],
                &[(&wrong_package, app.hash, &app.root)],
                &producers
            ),
            Err(DocBuildError::Binding(_))
        ));
        let other = Publication::new("app", [":: different publication\n", ""]);
        assert!(matches!(
            authenticate_doc_imports(
                &registry,
                &workspace,
                &plans[0],
                &[(&other.manifest.package, other.hash, &other.root)],
                &producers
            ),
            Err(DocBuildError::Binding(_))
        ));
    }

    #[test]
    fn doc10_lower_reader_refusals_and_stale_inputs_remain_refusals() {
        use mizar_artifact::manifest::ManifestError;
        let mut app = Publication::new("app", ["", ""]);
        let mut dep = Publication::new("dep", ["", ""]);
        let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
        let root = plans
            .iter()
            .find(|plan| plan.request.package == app.manifest.package)
            .unwrap();
        let producers = inputs(&app, &views[0]);
        let inventory = [(&dep.manifest.package, dep.hash, dep.root.as_path())];
        let path = dep.root.join(
            dep.manifest.modules[1]
                .module_summary_file
                .as_ref()
                .unwrap(),
        );
        let bytes = std::fs::read(&path).unwrap();
        std::fs::write(&path, b"{}").unwrap();
        let lower = read_published_module_summary_index(&dep.root, dep.hash).unwrap_err();
        let error = authenticate_doc_imports(&registry, &workspace, root, &inventory, &producers)
            .unwrap_err();
        assert_eq!(error.to_string(), lower.to_string());
        assert!(
            matches!(error, DocBuildError::Publication(ManifestError::StoreIo(_))),
            "{error:?}"
        );
        std::fs::write(path, bytes).unwrap();
        let manifest_path = dep.root.join("artifact-manifest.json");
        let manifest_bytes = std::fs::read(&manifest_path).unwrap();
        let mut unsupported =
            mizar_artifact::manifest::artifact_manifest_json(&dep.manifest).unwrap();
        let mizar_artifact::store::CanonicalJson::Object(fields) = &mut unsupported else {
            panic!("manifest object");
        };
        fields.insert(
            "schema_version".into(),
            mizar_artifact::store::CanonicalJson::string("9.0"),
        );
        std::fs::write(
            &manifest_path,
            mizar_artifact::store::canonical_json_bytes(&unsupported),
        )
        .unwrap();
        assert!(matches!(
            authenticate_doc_imports(&registry, &workspace, root, &inventory, &producers),
            Err(DocBuildError::Publication(ManifestError::SchemaVersion(_)))
        ));
        std::fs::write(manifest_path, manifest_bytes).unwrap();
        assert!(matches!(
            authenticate_doc_imports(
                &registry,
                &workspace,
                root,
                &[(
                    &dep.manifest.package,
                    mizar_session::hash_text("wrong publication"),
                    &dep.root
                )],
                &producers
            ),
            Err(DocBuildError::Publication(_))
        ));
        let mut changed = root.clone();
        changed.index.modules.clear();
        assert!(matches!(
            authenticate_doc_imports(&registry, &workspace, &changed, &inventory, &producers),
            Err(DocBuildError::Binding(_))
        ));
        let snapshot = registry.get(root.snapshot).unwrap();
        registry
            .create_snapshot(
                root.build_request,
                SnapshotInput {
                    workspace_root: workspace.clone(),
                    source_versions: Vec::new(),
                    dependency_artifacts: Vec::new(),
                    lockfile_hash: snapshot.lockfile_hash,
                    toolchain: snapshot.toolchain.clone(),
                    verifier_config_hash: snapshot.verifier_config_hash,
                },
            )
            .unwrap();
        assert!(matches!(
            authenticate_doc_imports(&registry, &workspace, root, &inventory, &producers),
            Err(DocBuildError::Binding(_))
        ));
    }

    #[test]
    fn doc10_authentication_leaves_raw_doc4_options_and_publication_bytes_unchanged() {
        let mut app = Publication::new("raw", ["", ""]);
        let (registry, workspace, mut plans, views) = context(&mut [&mut app]);
        let root = &mut plans[0];
        root.request.import_order.insert(
            app.summaries[0].module.clone(),
            Some(vec![app.summaries[1].module.clone()]),
        );
        root.request.dependency_indexes = Some(vec![DependencyDocIndexRef {
            package: app.manifest.package.clone(),
            publication_hash: app.hash,
            path: app.root.join("unavailable-doc4-index"),
        }]);
        let root = build_doc_plans(
            &registry,
            root.build_request,
            root.snapshot,
            &workspace,
            &DocBuildRequest {
                profile: root.profile.clone(),
                publications: vec![root.request.clone()],
            },
        )
        .unwrap()
        .remove(0);
        let before = root.clone();
        let bytes = std::fs::read(app.root.join("artifact-manifest.json")).unwrap();
        let result =
            authenticate_doc_imports(&registry, &workspace, &root, &[], &inputs(&app, &views[0]))
                .unwrap();
        assert_eq!(result.closure_coverage(), DocImportCoverage::Complete);
        assert_eq!(root, before);
        assert_eq!(
            std::fs::read(app.root.join("artifact-manifest.json")).unwrap(),
            bytes
        );
        assert!(!app.root.join("out").exists());
        assert!(!app.root.join("unavailable-doc4-index").exists());
    }

    fn theorem_publication(package: &str, texts: [&str; 2]) -> Publication {
        let mut publication = Publication::new(package, texts);
        for (index, artifact) in publication.artifacts.iter_mut().enumerate() {
            let export = &mut artifact.exports[0];
            export.export_kind = "theorem".into();
            export.fully_qualified_name = format!("{package}::module_{index}::T");
            let lexical = mizar_lexer::preprocess_source_for_lexing(texts[index]).lexical_text;
            export.source_range.start_byte = lexical.find("theorem").unwrap() as u64;
            export.source_range.end_byte = lexical.len() as u64;
        }
        publication.publish();
        publication
    }

    fn theorem_endpoint(publication: &Publication, index: usize) -> DirectByEndpoint {
        DirectByEndpoint {
            module: publication.artifacts[index].module.clone(),
            publication_hash: publication.hash,
            export: publication.artifacts[index].exports[0].clone(),
        }
    }

    fn citation_projection(
        publication: &Publication,
        index: usize,
        targets: Vec<DirectByTarget>,
    ) -> DirectByProjection {
        // These are explicit original-compilation bindings, supplied in syntax encounter order.
        let mut targets = targets.into_iter();
        // This structural producer fixture does not republish or authenticate
        // captured metadata on the legacy on-disk artifact profiles.
        let mut captured = publication.artifacts[index].clone();
        let source = &publication.frontend[index].source;
        captured.provenance.captured_source =
            Some((source.source_id, source.origin.clone(), source.source_hash));
        let projection = project_frontend_direct_by(
            &publication.frontend[index],
            &captured,
            publication.hash,
            |_| Some(publication.artifacts[index].exports[0].clone()),
            |_, _| targets.next().expect("original target binding"),
        )
        .unwrap();
        assert!(targets.next().is_none());
        projection
    }

    #[test]
    fn doc10_direct_by_repeated_self_and_cross_package_occurrences_remain_original() {
        let mut app = theorem_publication(
            "app",
            [
                "import dep.module_0 as D; theorem T: thesis proof thus thesis by T, T; thus thesis by D; end;",
                "theorem T: thesis;",
            ],
        );
        let mut dep = theorem_publication("dep", ["theorem T: thesis by U;", "theorem T: thesis;"]);
        let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
        let producers = inputs(&app, &views[0])
            .into_iter()
            .chain(inputs(&dep, &views[1]))
            .collect::<Vec<_>>();
        let imports = authenticate_doc_imports(
            &registry,
            &workspace,
            &plans[0],
            &[(&dep.manifest.package, dep.hash, &dep.root)],
            &producers,
        )
        .unwrap();
        let own = DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0)));
        let external = DirectByTarget::Theorem(Box::new(theorem_endpoint(&dep, 0)));
        let projections = [
            citation_projection(&app, 0, vec![own.clone(), own, external.clone()]),
            citation_projection(&app, 1, vec![]),
            citation_projection(
                &dep,
                0,
                vec![DirectByTarget::Theorem(Box::new(theorem_endpoint(&dep, 1)))],
            ),
            citation_projection(&dep, 1, vec![]),
        ];
        for sources in [
            projections.iter().collect::<Vec<_>>(),
            projections.iter().rev().collect(),
        ] {
            let result = authenticate_doc_direct_by(&imports, &sources).unwrap();
            assert_eq!(result.citation_coverage(), DocImportCoverage::Complete);
            assert_eq!(result.producers().len(), 4);
            for projected in result.producers() {
                let original = projections
                    .iter()
                    .find(|view| view.module() == projected.module())
                    .unwrap();
                assert_eq!(projected.occurrences(), original.occurrences());
            }
        }
        let source = &projections[0];
        let occurrences = source.occurrences();
        assert_eq!(
            occurrences
                .iter()
                .map(|edge| (edge.by_ordinal, edge.target_ordinal))
                .collect::<Vec<_>>(),
            [(0, 0), (0, 1), (1, 0)]
        );
        assert_eq!(occurrences[0].target, occurrences[1].target);
        assert_eq!(occurrences[2].target, external);
        // app::module_0 -> dep::module_0 -> dep::module_1 stays two direct edges.
        assert!(occurrences.iter().all(
            |edge| edge.target != DirectByTarget::Theorem(Box::new(theorem_endpoint(&dep, 1)))
        ));
        assert_ne!(occurrences[0].target_range, occurrences[1].target_range);
        assert_ne!(occurrences[0].by_range, occurrences[2].by_range);
        assert!(source.examinations()[0].proof_range.is_some());
        assert_eq!(source.captured_source().0, app.frontend[0].source.source_id);
        assert_eq!(source.source_hash(), app.artifacts[0].source_hash);
    }

    #[test]
    fn doc10_direct_by_complete_empty_requires_every_original_theorem_examination() {
        let mut app = theorem_publication("empty", ["theorem T: thesis;"; 2]);
        let (registry, workspace, plans, views) = context(&mut [&mut app]);
        let imports = authenticate_doc_imports(
            &registry,
            &workspace,
            &plans[0],
            &[],
            &inputs(&app, &views[0]),
        )
        .unwrap();
        let projections = [
            citation_projection(&app, 0, vec![]),
            citation_projection(&app, 1, vec![]),
        ];
        let complete =
            authenticate_doc_direct_by(&imports, &[&projections[0], &projections[1]]).unwrap();
        assert_eq!(complete.citation_coverage(), DocImportCoverage::Complete);
        assert!(
            complete
                .producers()
                .iter()
                .all(|view| view.occurrences().is_empty() && view.examinations().len() == 1)
        );
        assert_eq!(
            authenticate_doc_direct_by(&imports, &[])
                .unwrap()
                .citation_coverage(),
            DocImportCoverage::Unavailable
        );
        let partial = authenticate_doc_direct_by(&imports, &[&projections[0]]).unwrap();
        assert_eq!(partial.citation_coverage(), DocImportCoverage::Incomplete);
        assert_eq!(
            partial.coverage(&app.summaries[1].module, app.hash),
            DocImportCoverage::Unavailable
        );
        let mut captured = app.artifacts[0].clone();
        captured.provenance.captured_source = Some(projections[0].captured_source().clone());
        let unexamined = project_frontend_direct_by(
            &app.frontend[0],
            &captured,
            app.hash,
            |_| None,
            |_, _| panic!("empty theorem has no by targets"),
        )
        .unwrap();
        let partial =
            authenticate_doc_direct_by(&imports, &[&unexamined, &projections[1]]).unwrap();
        assert_eq!(
            partial.coverage(&app.summaries[0].module, app.hash),
            DocImportCoverage::Incomplete
        );
        assert_eq!(imports.closure_coverage(), DocImportCoverage::Complete);
        // Equal content cannot replace an available authenticated source identity.
        let mut foreign = app.frontend[1].clone();
        foreign.source.module_path = app.frontend[0].source.module_path.clone();
        foreign.source.normalized_path = app.frontend[0].source.normalized_path.clone();
        foreign.source.file_path = app.frontend[0].source.file_path.clone();
        captured.provenance.captured_source = Some(projections[1].captured_source().clone());
        let foreign = project_frontend_direct_by(
            &foreign,
            &captured,
            app.hash,
            |_| Some(app.artifacts[0].exports[0].clone()),
            |_, _| panic!("no by targets"),
        )
        .unwrap();
        assert_eq!(foreign.source_hash(), projections[0].source_hash());
        assert_ne!(
            foreign.captured_source().0,
            projections[0].captured_source().0
        );
        assert!(matches!(
            authenticate_doc_direct_by(&imports, &[&foreign]),
            Err(DocBuildError::Binding(_))
        ));
    }

    #[test]
    fn doc10_direct_by_missing_package_and_unmapped_endpoint_keep_known_occurrences() {
        let mut app = theorem_publication(
            "app",
            [
                "import dep.module_0 as D; theorem T: thesis by D;",
                "theorem T: thesis;",
            ],
        );
        let mut dep = theorem_publication("dep", ["theorem T: thesis;"; 2]);
        let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
        let imports = authenticate_doc_imports(
            &registry,
            &workspace,
            &plans[0],
            &[],
            &inputs(&app, &views[0]),
        )
        .unwrap();
        let known = citation_projection(
            &app,
            0,
            vec![DirectByTarget::Theorem(Box::new(theorem_endpoint(&dep, 0)))],
        );
        let empty = citation_projection(&app, 1, vec![]);
        let result = authenticate_doc_direct_by(&imports, &[&known, &empty]).unwrap();
        assert_eq!(result.citation_coverage(), DocImportCoverage::Incomplete);
        assert_eq!(result.producers()[0].occurrences(), known.occurrences());
        let unmapped = citation_projection(&app, 0, vec![DirectByTarget::Unmapped]);
        let result = authenticate_doc_direct_by(&imports, &[&unmapped, &empty]).unwrap();
        assert_eq!(
            result.coverage(&app.summaries[0].module, app.hash),
            DocImportCoverage::Incomplete
        );
        assert_eq!(result.producers()[0].occurrences().len(), 1);
        assert_eq!(
            result.producers()[0].occurrences()[0].target,
            DirectByTarget::Unmapped
        );
    }

    #[test]
    fn doc10_direct_by_scope_rejects_duplicate_foreign_and_non_theorem_bindings() {
        let mut app =
            theorem_publication("scope", ["theorem T: thesis by T;", "theorem T: thesis;"]);
        let mut omitted = app.artifacts[1].exports[0].clone();
        omitted.origin_id.push_str("-unexamined");
        app.artifacts[1].exports.push(omitted);
        app.publish();
        let mut foreign = theorem_publication("foreign", ["theorem T: thesis;"; 2]);
        let (registry, workspace, plans, views) = context(&mut [&mut app, &mut foreign]);
        let root = plans
            .iter()
            .find(|plan| plan.request.package == app.manifest.package)
            .unwrap();
        let imports =
            authenticate_doc_imports(&registry, &workspace, root, &[], &inputs(&app, &views[0]))
                .unwrap();
        let source = citation_projection(
            &app,
            0,
            vec![DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0)))],
        );
        let empty = citation_projection(&app, 1, vec![]);
        let partial = authenticate_doc_direct_by(&imports, &[&source, &empty]).unwrap();
        assert_eq!(
            partial.coverage(&app.summaries[1].module, app.hash),
            DocImportCoverage::Incomplete
        );
        let outside = citation_projection(&foreign, 0, vec![]);
        for producers in [&[&source, &source][..], &[&source, &outside][..]] {
            assert!(matches!(
                authenticate_doc_direct_by(&imports, producers),
                Err(DocBuildError::Binding(_))
            ));
        }
        for mutation in 0..3 {
            let mut endpoint = theorem_endpoint(&app, 0);
            match mutation {
                0 => endpoint.export.origin_id.push_str("-forged"),
                1 => endpoint.export.export_kind = "definition".into(),
                _ => endpoint.publication_hash = mizar_session::hash_text("wrong publication"),
            }
            let invalid =
                citation_projection(&app, 0, vec![DirectByTarget::Theorem(Box::new(endpoint))]);
            assert!(matches!(
                authenticate_doc_direct_by(&imports, &[&invalid]),
                Err(DocBuildError::Binding(_))
            ));
        }
        // Two original theorem items cannot share one examination/occurrence owner.
        let mut duplicate = theorem_publication(
            "duplicate-scope",
            [
                "theorem A: thesis by A; theorem B: thesis by B;",
                "theorem T: thesis;",
            ],
        );
        let (registry, workspace, plans, views) = context(&mut [&mut duplicate]);
        let imports = authenticate_doc_imports(
            &registry,
            &workspace,
            &plans[0],
            &[],
            &inputs(&duplicate, &views[0]),
        )
        .unwrap();
        let invalid = citation_projection(&duplicate, 0, vec![DirectByTarget::Unmapped; 2]);
        assert_eq!(invalid.examinations().len(), 2);
        assert_eq!(
            invalid.occurrences()[0].by_ordinal,
            invalid.occurrences()[1].by_ordinal
        );
        assert!(matches!(
            authenticate_doc_direct_by(&imports, &[&invalid]),
            Err(DocBuildError::Binding(_))
        ));
    }

    #[test]
    fn doc10_direct_by_stale_publication_cannot_reuse_original_projection() {
        let mut app = theorem_publication("stale", ["theorem T: thesis;"; 2]);
        let (_, _, _, _) = context(&mut [&mut app]);
        let old = citation_projection(&app, 0, vec![]);
        app.artifacts[0].exports[0].origin_id.push_str("-changed");
        app.publish();
        let (registry, workspace, plans, views) = context(&mut [&mut app]);
        let imports = authenticate_doc_imports(
            &registry,
            &workspace,
            &plans[0],
            &[],
            &inputs(&app, &views[0]),
        )
        .unwrap();
        assert_ne!(old.publication_hash(), app.hash);
        assert!(matches!(
            authenticate_doc_direct_by(&imports, &[&old]),
            Err(DocBuildError::Binding(_))
        ));
    }

    #[test]
    fn doc10_direct_by_does_not_synthesize_edges_from_evidence_or_doc_links() {
        let mut app = theorem_publication(
            "docs",
            [
                "::: @see T\n::: [T](T)\ntheorem T: thesis;",
                "theorem T: thesis;",
            ],
        );
        let (registry, workspace, plans, views) = context(&mut [&mut app]);
        let before = plans[0].clone();
        let bytes = std::fs::read(app.root.join("artifact-manifest.json")).unwrap();
        assert!(!app.artifacts[0].proof_witnesses.is_empty());
        let imports = authenticate_doc_imports(
            &registry,
            &workspace,
            &plans[0],
            &[],
            &inputs(&app, &views[0]),
        )
        .unwrap();
        let projections = [
            citation_projection(&app, 0, vec![]),
            citation_projection(&app, 1, vec![]),
        ];
        let result =
            authenticate_doc_direct_by(&imports, &[&projections[0], &projections[1]]).unwrap();
        assert_eq!(result.citation_coverage(), DocImportCoverage::Complete);
        assert!(
            result
                .producers()
                .iter()
                .all(|view| view.occurrences().is_empty())
        );
        assert_eq!(plans[0], before);
        assert_eq!(
            std::fs::read(app.root.join("artifact-manifest.json")).unwrap(),
            bytes
        );
        assert!(!app.root.join("out").exists());
    }

    mod allocations {
        use super::*;
        use mizar_artifact::module_summary::ExportedLabelSummary;
        use mizar_doc::allocations::*;

        const VERSION: &str = "specification-v1";

        fn publication(items: &[(&str, &str)]) -> Publication {
            let mut app = Publication::new("allocations", ["", ""]);
            for index in 0..2 {
                let template = app.artifacts[index].exports[0].clone();
                app.artifacts[index].exports.clear();
                let rows = if index == 0 {
                    items
                } else {
                    &[("unaffected.Exact", "Unchanged")][..]
                };
                for (ordinal, (fqn, short)) in rows.iter().enumerate() {
                    let mut export = template.clone();
                    export.origin_id = format!("allocation-export-{index}-{ordinal}");
                    export.fully_qualified_name = (*fqn).into();
                    app.summaries[index]
                        .exported_labels
                        .push(ExportedLabelSummary {
                            origin_id: format!("allocation-label-{index}-{ordinal}"),
                            label: (*short).into(),
                            owner_fully_qualified_name: (*fqn).into(),
                            visibility: "public".into(),
                            source_range: export.source_range,
                            target_kind: "theorem".into(),
                        });
                    app.artifacts[index].exports.push(export);
                }
                app.summaries[index].refresh_interface_hash().unwrap();
            }
            app.publish();
            app
        }

        fn authenticated(app: &mut Publication) -> AuthenticatedDocImports {
            let (registry, workspace, plans, views) = context(&mut [&mut *app]);
            authenticate_doc_imports(
                &registry,
                &workspace,
                &plans[0],
                &[],
                &inputs(app, &views[0]),
            )
            .unwrap()
        }

        fn table(app: &Publication) -> DocAllocationTable {
            DocAllocationTable {
                output_root: app.root.join("out"),
                coverage: DocImportCoverage::Complete,
                pages: app
                    .artifacts
                    .iter()
                    .enumerate()
                    .map(|(index, artifact)| DocPageAllocation {
                        path: format!("pages/module-{index}.html"),
                        module: Some((artifact.module.clone(), app.hash)),
                        items: artifact
                            .exports
                            .iter()
                            .map(|export| DocItemAllocation {
                                export: export.clone(),
                                label: app.summaries[index]
                                    .exported_labels
                                    .iter()
                                    .find(|label| {
                                        label.owner_fully_qualified_name == export.fully_qualified_name
                                    })
                                    .cloned(),
                                alias: None,
                            })
                            .collect(),
                        section_ids: vec![],
                    })
                    .collect(),
                sections: None,
            }
        }

        fn validate(
            app: &Publication,
            imports: &AuthenticatedDocImports,
            table: DocAllocationTable,
        ) -> Result<ValidatedDocAllocations, DocBuildError> {
            validate_doc_allocations(imports, &app.root.join("out"), VERSION, table)
        }

        fn item<'a>(
            result: &'a ValidatedDocAllocations,
            app: &Publication,
            ordinal: usize,
        ) -> Option<(&'a str, &'a str, Option<&'a str>)> {
            result.item(
                &app.artifacts[0].module,
                app.hash,
                &app.artifacts[0].exports[ordinal],
            )
        }

        #[test]
        fn doc10_allocation_bound_publications_preserve_upstream_inputs() {
            let mut app = publication(&[("exact.FQN", "StoredLabel")]);
            let (registry, workspace, plans, views) = context(&mut [&mut app]);
            let before = plans[0].clone();
            let bytes = std::fs::read(app.root.join("artifact-manifest.json")).unwrap();
            let imports = authenticate_doc_imports(
                &registry,
                &workspace,
                &plans[0],
                &[],
                &inputs(&app, &views[0]),
            )
            .unwrap();
            let saved = imports.clone();
            let citations = authenticate_doc_direct_by(&imports, &[]).unwrap();
            let original = table(&app);
            let valid = validate(&app, &imports, original.clone()).unwrap();
            assert_eq!(valid.output_root(), original.output_root);
            assert_eq!(
                item(&valid, &app, 0),
                Some(("pages/module-0.html", "exact.FQN", None))
            );
            for mutation in 0..10 {
                let mut forged = original.clone();
                match mutation {
                    0 => forged.output_root.push("other-root"),
                    1 => forged.pages[0]
                        .module
                        .as_mut()
                        .unwrap()
                        .0
                        .package_id
                        .push_str("-foreign"),
                    2 => {
                        forged.pages[0].module.as_mut().unwrap().0.package_version = Some("2.0".into())
                    }
                    3 => {
                        forged.pages[0].module.as_mut().unwrap().0.lockfile_identity =
                            Some("foreign-lock".into())
                    }
                    4 => {
                        forged.pages[0].module.as_mut().unwrap().1 =
                            mizar_session::hash_text("stale publication")
                    }
                    5 => forged.pages[0].items[0]
                        .export
                        .origin_id
                        .push_str("-foreign"),
                    6 => forged.pages[0].items[0]
                        .label
                        .as_mut()
                        .unwrap()
                        .origin_id
                        .push_str("-foreign"),
                    7 => {
                        forged.pages[0].items[0].label =
                            Some(app.summaries[1].exported_labels[0].clone())
                    }
                    8 => forged.pages[0].items[0]
                        .label
                        .as_mut()
                        .unwrap()
                        .label
                        .push_str("-guessed"),
                    _ => forged.pages[0].module = None,
                }
                assert!(
                    matches!(
                        validate(&app, &imports, forged),
                        Err(DocBuildError::Binding(_))
                    ),
                    "mutation {mutation}"
                );
            }
            assert_eq!(imports, saved);
            assert_eq!(
                authenticate_doc_direct_by(&imports, &[]).unwrap(),
                citations
            );
            assert_eq!(plans[0], before);
            assert_eq!(
                std::fs::read(app.root.join("artifact-manifest.json")).unwrap(),
                bytes
            );
            assert!(!app.root.join("out").exists());
            // Import and direct-by coverage remain independent of destination readiness.
            let unavailable =
                authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &[]).unwrap();
            assert_eq!(
                unavailable.closure_coverage(),
                DocImportCoverage::Unavailable
            );
            assert!(item(&validate(&app, &unavailable, original).unwrap(), &app, 0).is_some());

            // Identical FQNs in separately authenticated packages/versions keep separate routes.
            let mut dependency = publication(&[("exact.FQN", "StoredLabel")]);
            dependency.manifest.package.package_id = "allocation-dependency".into();
            dependency.manifest.package.package_version = Some("2.0.0".into());
            for (artifact, summary) in dependency
                .artifacts
                .iter_mut()
                .zip(&mut dependency.summaries)
            {
                artifact.module.package_id = dependency.manifest.package.package_id.clone();
                artifact.module.package_version = dependency.manifest.package.package_version.clone();
                summary.module = artifact.module.clone();
                summary.refresh_interface_hash().unwrap();
            }
            let (registry, workspace, plans, _) = context(&mut [&mut app, &mut dependency]);
            let root = plans
                .iter()
                .find(|plan| plan.request.package == app.manifest.package)
                .unwrap();
            let imports = authenticate_doc_imports(
                &registry,
                &workspace,
                root,
                &[(
                    &dependency.manifest.package,
                    dependency.hash,
                    dependency.root.as_path(),
                )],
                &[],
            )
            .unwrap();
            let mut combined = table(&app);
            for mut page in table(&dependency).pages {
                page.path = format!("dependency-v2/{}", page.path);
                combined.pages.push(page);
            }
            for reverse in [false, true] {
                if reverse {
                    combined.pages.reverse();
                }
                let valid = validate(&app, &imports, combined.clone()).unwrap();
                assert_eq!(item(&valid, &app, 0).unwrap().0, "pages/module-0.html");
                let export = &dependency.artifacts[0].exports[0];
                assert_eq!(
                    valid.item(&dependency.artifacts[0].module, dependency.hash, export),
                    Some(("dependency-v2/pages/module-0.html", "exact.FQN", None))
                );
                assert!(
                    valid
                        .item(&dependency.artifacts[0].module, app.hash, export)
                        .is_none()
                );
            }
        }

        #[test]
        fn doc10_allocation_validates_entire_path_namespace_and_coverage() {
            let mut app = publication(&[("exact.FQN", "StoredLabel")]);
            let imports = authenticated(&mut app);
            let original = table(&app);
            for path in [
                "",
                "/absolute.html",
                "../escape.html",
                "a/../b",
                "./a",
                "a//b",
                "a/",
                "a\\b",
                "a\0b",
                "C:/drive.html",
            ] {
                let mut forged = original.clone();
                forged.pages[0].path = path.into();
                assert!(
                    matches!(
                        validate(&app, &imports, forged),
                        Err(DocBuildError::Binding(_))
                    ),
                    "{path:?}"
                );
            }
            for mutation in 0..5 {
                let mut forged = original.clone();
                match mutation {
                    0 => forged.pages[1].path = forged.pages[0].path.clone(),
                    1 => forged.pages[1].path = format!("{}/child", forged.pages[0].path),
                    2 => {
                        forged.pages[0].path = "parent/child".into();
                        forged.pages[1].path = "parent".into();
                    }
                    3 => forged.pages[1].module = forged.pages[0].module.clone(),
                    _ => forged.pages.push(DocPageAllocation {
                        path: original.pages[0].path.clone(),
                        module: None,
                        items: vec![],
                        section_ids: vec![],
                    }),
                }
                for coverage in [
                    DocImportCoverage::Complete,
                    DocImportCoverage::Incomplete,
                    DocImportCoverage::Unavailable,
                ] {
                    forged.coverage = coverage;
                    assert!(
                        matches!(
                            validate(&app, &imports, forged.clone()),
                            Err(DocBuildError::Binding(_))
                        ),
                        "mutation {mutation}, {coverage:?}"
                    );
                }
            }
            for coverage in [
                DocImportCoverage::Incomplete,
                DocImportCoverage::Unavailable,
            ] {
                let mut partial = original.clone();
                partial.coverage = coverage;
                let result = validate(&app, &imports, partial).unwrap();
                assert_eq!(result.coverage(), coverage);
                assert!(
                    result
                        .module_page(&app.summaries[0].module, app.hash)
                        .is_none()
                );
                assert!(item(&result, &app, 0).is_none());
            }
            // Exact spelling is retained; allocation does not choose case or directory policy.
            let mut distinct = original;
            distinct.pages[0].path = "Pages/É.html".into();
            distinct.pages[1].path = "pages/é.html".into();
            assert_eq!(
                validate(&app, &imports, distinct)
                    .unwrap()
                    .module_page(&app.summaries[0].module, app.hash),
                Some("Pages/É.html")
            );
        }

        #[test]
        fn doc10_allocation_full_anchors_block_only_affected_destinations() {
            let mut app = publication(&[("m.É%#", "Authoritative"), ("other.Exact", "Other")]);
            let imports = authenticated(&mut app);
            let mut supplied = table(&app);
            supplied.pages[0].items[0].label = None;
            supplied.pages[0].items[1].alias = Some("Other".into());
            let missing = validate(&app, &imports, supplied).unwrap();
            assert!(item(&missing, &app, 0).is_none());
            assert_eq!(
                item(&missing, &app, 1),
                Some(("pages/module-0.html", "other.Exact", None))
            );
            assert!(
                missing
                    .module_page(&app.summaries[0].module, app.hash)
                    .is_some()
            );
            let mut duplicate = table(&app);
            let repeated = duplicate.pages[0].items[0].clone();
            duplicate.pages[0].items.push(repeated);
            assert_eq!(
                item(
                    &validate(&app, &imports, duplicate.clone()).unwrap(),
                    &app,
                    0
                )
                .unwrap()
                .1,
                "m.É%#"
            );
            duplicate.pages[0].items.last_mut().unwrap().label = None;
            assert!(matches!(
                validate(&app, &imports, duplicate),
                Err(DocBuildError::Binding(_))
            ));
            for section in ["m.É%#", "other.Exact"] {
                let mut collision = table(&app);
                collision.pages[0].section_ids.push(section.into());
                let result = validate(&app, &imports, collision).unwrap();
                assert!(item(&result, &app, 0).is_none());
                assert!(
                    result
                        .module_page(&app.summaries[0].module, app.hash)
                        .is_none()
                );
                assert!(
                    result
                        .module_page(&app.summaries[1].module, app.hash)
                        .is_some()
                );
            }
            let mut duplicate_app = publication(&[("duplicate.FQN", "One"), ("duplicate.FQN", "Two")]);
            let duplicate_imports = authenticated(&mut duplicate_app);
            let blocked = validate(&duplicate_app, &duplicate_imports, table(&duplicate_app)).unwrap();
            assert!(item(&blocked, &duplicate_app, 0).is_none());
            assert!(item(&blocked, &duplicate_app, 1).is_none());
            assert!(
                blocked
                    .module_page(&duplicate_app.summaries[0].module, duplicate_app.hash)
                    .is_none()
            );
            assert!(
                blocked
                    .module_page(&duplicate_app.summaries[1].module, duplicate_app.hash)
                    .is_some()
            );
        }

        #[test]
        fn doc10_allocation_aliases_require_authoritative_unique_collision_free_labels() {
            let mut app = publication(&[
                ("full.One", "Unique"),
                ("full.Two", "Shared"),
                ("full.Three", "Shared"),
                ("full.Four", "full.One"),
                ("full.Five", "section-id"),
            ]);
            let imports = authenticated(&mut app);
            let mut supplied = table(&app);
            supplied.pages[0].section_ids.push("section-id".into());
            for row in &mut supplied.pages[0].items {
                row.alias = row.label.as_ref().map(|label| label.label.clone());
            }
            // Shared labels collide even when only one of their targets requests an alias.
            for both_request in [false, true] {
                supplied.pages[0].items[2].alias = both_request.then(|| "Shared".into());
                for reverse in [false, true] {
                    let mut ordered = supplied.clone();
                    if reverse {
                        ordered.pages.reverse();
                        for page in &mut ordered.pages {
                            page.items.reverse();
                        }
                    }
                    let result = validate(&app, &imports, ordered).unwrap();
                    assert_eq!(item(&result, &app, 0).unwrap().2, Some("Unique"));
                    for ordinal in 1..5 {
                        assert_eq!(item(&result, &app, ordinal).unwrap().2, None);
                    }
                    for ordinal in 0..5 {
                        assert_eq!(
                            item(&result, &app, ordinal).unwrap().1,
                            app.artifacts[0].exports[ordinal].fully_qualified_name
                        );
                    }
                }
            }
            supplied.pages[0].items[0].alias = Some("Invented".into());
            assert_eq!(
                item(
                    &validate(&app, &imports, supplied.clone()).unwrap(),
                    &app,
                    0
                )
                .unwrap()
                .2,
                None
            );
            supplied.pages[0].items[0].alias = Some("Unique".into());
            supplied.pages[0].items[2].label = None;
            let unknown_labels = validate(&app, &imports, supplied).unwrap();
            assert_eq!(item(&unknown_labels, &app, 0).unwrap().2, None);
            assert!(item(&unknown_labels, &app, 2).is_none());
        }

        #[test]
        fn doc10_allocation_sections_retain_version_coverage_and_exact_existence() {
            let mut app = publication(&[("full.One", "Stored")]);
            let imports = authenticated(&mut app);
            let mut supplied = table(&app);
            supplied.pages[0].section_ids.push("sec-20-5-1".into());
            let unavailable = validate(&app, &imports, supplied.clone()).unwrap();
            assert_eq!(
                unavailable.section_coverage(),
                DocImportCoverage::Unavailable
            );
            assert_eq!(unavailable.section("§20.5.1"), None);
            supplied.sections = Some(DocSectionIndex {
                version: VERSION.into(),
                coverage: DocImportCoverage::Complete,
                sections: vec![],
            });
            let empty = validate(&app, &imports, supplied.clone()).unwrap();
            assert_eq!(empty.section_coverage(), DocImportCoverage::Complete);
            assert_eq!(empty.section("§20.5.1"), None);
            supplied
                .sections
                .as_mut()
                .unwrap()
                .sections
                .push(DocSectionAllocation {
                    id: "§20.5.1".into(),
                    path: supplied.pages[0].path.clone(),
                    fragment: "sec-20-5-1".into(),
                });
            for coverage in [
                DocImportCoverage::Complete,
                DocImportCoverage::Incomplete,
                DocImportCoverage::Unavailable,
            ] {
                supplied.sections.as_mut().unwrap().coverage = coverage;
                let result = validate(&app, &imports, supplied.clone()).unwrap();
                assert_eq!(result.section_coverage(), coverage);
                assert_eq!(result.section("§unknown"), None);
                assert_eq!(
                    result.section("§20.5.1"),
                    if coverage == DocImportCoverage::Unavailable {
                        None
                    } else {
                        Some(("pages/module-0.html", "sec-20-5-1"))
                    }
                );
            }
            supplied.sections.as_mut().unwrap().coverage = DocImportCoverage::Complete;
            for mutation in 0..6 {
                let mut invalid = supplied.clone();
                let index = invalid.sections.as_mut().unwrap();
                match mutation {
                    0 => index.version.push_str("-wrong"),
                    1 => index.sections.push(index.sections[0].clone()),
                    2 => index.sections[0].path = "missing.html".into(),
                    3 => index.sections[0].fragment = "missing-fragment".into(),
                    4 => index.sections[0].fragment = "full.One".into(),
                    _ => invalid.pages[0].section_ids.push("sec-20-5-1".into()),
                }
                assert!(
                    matches!(
                        validate(&app, &imports, invalid),
                        Err(DocBuildError::Binding(_))
                    ),
                    "mutation {mutation}"
                );
            }
            let mut blocked = supplied.clone();
            blocked.pages[0].section_ids.push("full.One".into());
            let result = validate(&app, &imports, blocked).unwrap();
            assert_eq!(result.section_coverage(), DocImportCoverage::Incomplete);
            assert_eq!(result.section("§20.5.1"), None);
            for coverage in [
                DocImportCoverage::Incomplete,
                DocImportCoverage::Unavailable,
            ] {
                let mut partial = supplied.clone();
                partial.coverage = coverage;
                let result = validate(&app, &imports, partial).unwrap();
                assert_eq!(result.section_coverage(), DocImportCoverage::Incomplete);
                assert_eq!(result.section("§20.5.1"), None);
            }
        }

        #[test]
        fn doc10_allocation_href_encoding_preserves_logical_ids_end_to_end() {
            assert_eq!(
                encode_doc_href("p/é%#.html", Some("m.é%#")),
                "p/%C3%A9%25%23.html#m.%C3%A9%25%23"
            );
            assert_eq!(
                encode_doc_href("AZaz09-._~/x y?+.html", Some("a/b#% é")),
                "AZaz09-._~/x%20y%3F%2B.html#a%2Fb%23%25%20%C3%A9"
            );
            assert_eq!(encode_doc_href("a.html", None), "a.html");
            assert_eq!(encode_doc_href("a.html", Some("")), "a.html#");
            let mut app = publication(&[("m.é%#", "ExactStoredLabel")]);
            let imports = authenticated(&mut app);
            let mut supplied = table(&app);
            supplied.pages[0].path = "p/é%#.html".into();
            let validated = validate(&app, &imports, supplied.clone()).unwrap();
            let (path, id, alias) = item(&validated, &app, 0).unwrap();
            assert_eq!(id, "m.é%#");
            assert_eq!(alias, None);
            assert_eq!(
                encode_doc_href(path, Some(id)),
                "p/%C3%A9%25%23.html#m.%C3%A9%25%23"
            );
            assert_eq!(id, app.artifacts[0].exports[0].fully_qualified_name);
            supplied.pages[0].items[0].label = None;
            assert!(
                item(
                    &validate(&app, &imports, supplied.clone()).unwrap(),
                    &app,
                    0
                )
                .is_none()
            );
            supplied.pages[0].path = "../é%#.html".into();
            assert_eq!(
                encode_doc_href(&supplied.pages[0].path, Some(id)),
                "../%C3%A9%25%23.html#m.%C3%A9%25%23"
            );
            assert!(matches!(
                validate(&app, &imports, supplied),
                Err(DocBuildError::Binding(_))
            ));
        }

        mod resolver {
            use super::*;
            use mizar_diagnostics::failure_record::{
                DiagnosticDetailValue as V, DiagnosticDraft, DiagnosticPrimaryLocation,
            };
            use mizar_doc::{
                comments::attach_comments,
                links::*,
                markdown::{ParsedComments, parse_comments},
            };

            fn document(app: &mut Publication, text: &str) {
                std::fs::write(app.root.join(&app.artifacts[0].source_file), text).unwrap();
                let hash = mizar_session::hash_text(text);
                app.artifacts[0].source_hash = hash;
                app.summaries[0].source_hash = hash;
                app.manifest.modules[0].source_hash = hash;
                app.publish();
            }

            fn occurrence(text: &str, raw: &str, interpreted: &str) -> ClassifiedDocOccurrence {
                let start = text.find(raw).unwrap();
                ClassifiedDocOccurrence {
                    block: 0,
                    range: start..start + raw.len(),
                    destination_ranges: std::iter::once(start..start + raw.len()).collect(),
                    form: DocReferenceForm::Explicit,
                    interpreted: Some(interpreted.into()),
                    classification: DocReferenceClassification::Label,
                }
            }

            fn resolve(
                parsed: &ParsedComments<'_, '_>,
                imports: &AuthenticatedDocImports,
                allocations: &ValidatedDocAllocations,
                occurrences: &[ClassifiedDocOccurrence],
            ) -> ResolvedDocLinks {
                let citations = authenticate_doc_direct_by(imports, &[]).unwrap();
                resolve_doc_links(
                    parsed,
                    imports,
                    &citations,
                    allocations,
                    VERSION,
                    occurrences,
                )
                .unwrap()
            }

            fn reference_warnings(result: &ResolvedDocLinks) -> Vec<&DiagnosticDraft> {
                result
                    .warnings
                    .iter()
                    .filter(|warning| {
                        matches!(
                            warning.details().entries().get("documentation.link.subject"),
                            Some(V::List(subject)) if subject[3] == V::String("reference".into())
                        )
                    })
                    .collect()
            }

            fn forwarding_publication(package: &str, label: &str, text: &str) -> Publication {
                let mut publication = publication(&[("placeholder.Owner", label)]);
                publication.manifest.package.package_id = package.into();
                for (index, (artifact, summary)) in publication
                    .artifacts
                    .iter_mut()
                    .zip(&mut publication.summaries)
                    .enumerate()
                {
                    artifact.module.package_id = package.into();
                    summary.module = artifact.module.clone();
                    for export in &mut artifact.exports {
                        export.fully_qualified_name = format!("{package}.module_{index}.Owner");
                        export.export_kind = "theorem".into();
                    }
                    for (label, export) in summary.exported_labels.iter_mut().zip(&artifact.exports)
                    {
                        label.owner_fully_qualified_name = export.fully_qualified_name.clone();
                    }
                    summary.exported_symbols = artifact
                        .exports
                        .iter()
                        .map(
                            |export| mizar_artifact::module_summary::ExportedSymbolSummary {
                                origin_id: export.origin_id.clone(),
                                fully_qualified_name: export.fully_qualified_name.clone(),
                                namespace_path: vec![],
                                visibility: "public".into(),
                                declaration_kind: export.export_kind.clone(),
                                source_range: export.source_range,
                                rendered_signature: export.rendered_signature.clone(),
                                interface_fingerprint: export.interface_fingerprint.digest,
                                proof_status: None,
                            },
                        )
                        .collect();
                    summary.refresh_interface_hash().unwrap();
                }
                document(&mut publication, text);
                publication
            }

            fn forwarding_allocations(
                app: &Publication,
                imports: &AuthenticatedDocImports,
                dependencies: &[&Publication],
            ) -> ValidatedDocAllocations {
                let mut supplied = table(app);
                for dependency in dependencies {
                    let mut pages = table(dependency).pages;
                    for page in &mut pages {
                        page.path =
                            format!("{}/{}", dependency.manifest.package.package_id, page.path);
                    }
                    supplied.pages.extend(pages);
                }
                validate(app, imports, supplied).unwrap()
            }

            #[test]
            fn doc10_resolver_forwarded_import_preserves_original_target_and_direct_route() {
                let mut app = forwarding_publication(
                    "app",
                    "App",
                    "import middle.module_0 as M;\n::: Leaf\n",
                );
                let mut middle = forwarding_publication(
                    "middle",
                    "Middle",
                    "import leaf.module_0 as L; export L;",
                );
                let mut leaf = forwarding_publication("leaf", "Leaf", "");
                let (registry, workspace, plans, views) =
                    context(&mut [&mut app, &mut middle, &mut leaf]);
                let producers = inputs(&app, &views[0])
                    .into_iter()
                    .chain(inputs(&middle, &views[1]))
                    .chain(inputs(&leaf, &views[2]))
                    .collect::<Vec<_>>();
                let inventory = [
                    (&middle.manifest.package, middle.hash, middle.root.as_path()),
                    (&leaf.manifest.package, leaf.hash, leaf.root.as_path()),
                ];
                let imports = authenticate_doc_imports(
                    &registry, &workspace, &plans[0], &inventory, &producers,
                )
                .unwrap();
                assert_eq!(imports.closure_coverage(), DocImportCoverage::Complete);
                let allocations = forwarding_allocations(&app, &imports, &[&middle, &leaf]);
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let result = resolve(
                    &parsed,
                    &imports,
                    &allocations,
                    &[occurrence(&parsed.blocks[0].text, "Leaf", "Leaf")],
                );
                let reference = &result.references[0];
                let target = DocLinkTarget {
                    module: leaf.artifacts[0].module.clone(),
                    publication_hash: leaf.hash,
                    export: leaf.artifacts[0].exports[0].clone(),
                    labels: leaf.summaries[0].exported_labels.clone(),
                };
                assert_eq!(
                    reference.outcome,
                    DocLinkOutcome::Linked {
                        href: "leaf/pages/module-0.html#leaf.module_0.Owner".into()
                    }
                );
                assert_eq!(reference.candidates, std::slice::from_ref(&target));
                assert_eq!(
                    reference.routes,
                    [DocLinkRoute {
                        candidate: target,
                        kind: "import",
                        position: Some(0),
                        endpoint: (middle.artifacts[0].module.clone(), middle.hash)
                    }]
                );
            }

            #[test]
            fn doc10_resolver_current_forwarding_precedes_ordinary_imports() {
                let mut app = forwarding_publication(
                    "app",
                    "App",
                    "import middle.module_0 as M, other.module_0 as O; export M;\n::: Leaf App\n",
                );
                let mut middle = forwarding_publication(
                    "middle",
                    "Middle",
                    "import leaf.module_0 as L; export L;",
                );
                let mut leaf = forwarding_publication("leaf", "Leaf", "");
                let mut other = forwarding_publication("other", "Leaf", "");
                let (registry, workspace, plans, views) =
                    context(&mut [&mut app, &mut middle, &mut leaf, &mut other]);
                let producers = [&app, &middle, &leaf, &other]
                    .into_iter()
                    .zip(&views)
                    .flat_map(|(publication, views)| inputs(publication, views))
                    .collect::<Vec<_>>();
                let inventory = [&middle, &leaf, &other]
                    .map(|p| (&p.manifest.package, p.hash, p.root.as_path()));
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                for missing_ordinary in [false, true] {
                    let producers = producers
                        .iter()
                        .filter(|(module, _, _)| !missing_ordinary || module.package_id != "other")
                        .cloned()
                        .collect::<Vec<_>>();
                    let inventory = &inventory[..if missing_ordinary { 2 } else { 3 }];
                    let imports = authenticate_doc_imports(
                        &registry, &workspace, &plans[0], inventory, &producers,
                    )
                    .unwrap();
                    let dependencies = if missing_ordinary {
                        vec![&middle, &leaf]
                    } else {
                        vec![&middle, &leaf, &other]
                    };
                    let allocations = forwarding_allocations(&app, &imports, &dependencies);
                    let text = &parsed.blocks[0].text;
                    let result = resolve(
                        &parsed,
                        &imports,
                        &allocations,
                        &[occurrence(text, "Leaf", "Leaf"), occurrence(text, "App", "App")],
                    );
                    for (reference, owner) in result.references.iter().zip([&leaf, &app]) {
                        assert!(matches!(reference.outcome, DocLinkOutcome::Linked { .. }));
                        assert_eq!(reference.candidates.len(), 1);
                        assert_eq!(reference.candidates[0].module, owner.artifacts[0].module);
                        assert_eq!(reference.routes.len(), 1);
                        assert_eq!(reference.routes[0].kind, "current");
                        assert_eq!(reference.routes[0].position, None);
                        assert_eq!(
                            reference.routes[0].endpoint,
                            (app.artifacts[0].module.clone(), app.hash)
                        );
                    }
                }
            }

            #[test]
            fn doc10_resolver_forwarded_duplicates_keep_routes_and_ignore_storage_order() {
                let mut app = forwarding_publication(
                    "app",
                    "App",
                    "import leaf.module_0 as L, middle.module_0 as M, middle.module_0 as M;\n::: Leaf\n",
                );
                let mut middle = forwarding_publication(
                    "middle",
                    "Middle",
                    "import leaf.module_0 as L; export L;",
                );
                let mut leaf = forwarding_publication("leaf", "Leaf", "");
                let (registry, workspace, plans, views) =
                    context(&mut [&mut app, &mut middle, &mut leaf]);
                let mut producers = inputs(&app, &views[0])
                    .into_iter()
                    .chain(inputs(&middle, &views[1]))
                    .chain(inputs(&leaf, &views[2]))
                    .collect::<Vec<_>>();
                let mut inventory = [
                    (&middle.manifest.package, middle.hash, middle.root.as_path()),
                    (&leaf.manifest.package, leaf.hash, leaf.root.as_path()),
                ];
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let mut previous = None;
                for _ in 0..2 {
                    let imports = authenticate_doc_imports(
                        &registry, &workspace, &plans[0], &inventory, &producers,
                    )
                    .unwrap();
                    let allocations = forwarding_allocations(&app, &imports, &[&middle, &leaf]);
                    let result = resolve(
                        &parsed,
                        &imports,
                        &allocations,
                        &[occurrence(&parsed.blocks[0].text, "Leaf", "Leaf")],
                    );
                    let reference = &result.references[0];
                    assert!(matches!(reference.outcome, DocLinkOutcome::Linked { .. }));
                    assert_eq!(reference.candidates.len(), 1);
                    assert_eq!(
                        reference
                            .routes
                            .iter()
                            .map(|r| (r.position, r.endpoint.clone()))
                            .collect::<Vec<_>>(),
                        [
                            (Some(0), (leaf.artifacts[0].module.clone(), leaf.hash)),
                            (Some(1), (middle.artifacts[0].module.clone(), middle.hash)),
                            (Some(2), (middle.artifacts[0].module.clone(), middle.hash))
                        ]
                    );
                    if let Some(previous) = &previous {
                        assert_eq!(reference, previous);
                    }
                    previous = Some(reference.clone());
                    inventory.reverse();
                    producers.reverse();
                }
            }

            #[test]
            fn doc10_resolver_distinct_forwarded_targets_are_ambiguous() {
                let mut app = forwarding_publication(
                    "app",
                    "App",
                    "import middle.module_0 as M;\n::: Leaf\n",
                );
                let mut middle = forwarding_publication(
                    "middle",
                    "Middle",
                    "import leaf.module_0 as L, other.module_0 as O; export L, O;",
                );
                let mut leaf = forwarding_publication("leaf", "Leaf", "");
                let mut other = forwarding_publication("other", "Leaf", "");
                let (registry, workspace, plans, views) =
                    context(&mut [&mut app, &mut middle, &mut leaf, &mut other]);
                let producers = [&app, &middle, &leaf, &other]
                    .into_iter()
                    .zip(&views)
                    .flat_map(|(publication, views)| inputs(publication, views))
                    .collect::<Vec<_>>();
                let inventory = [&middle, &leaf, &other]
                    .map(|p| (&p.manifest.package, p.hash, p.root.as_path()));
                let imports = authenticate_doc_imports(
                    &registry, &workspace, &plans[0], &inventory, &producers,
                )
                .unwrap();
                let allocations = forwarding_allocations(&app, &imports, &[&middle, &leaf, &other]);
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let result = resolve(
                    &parsed,
                    &imports,
                    &allocations,
                    &[occurrence(&parsed.blocks[0].text, "Leaf", "Leaf")],
                );
                let reference = &result.references[0];
                assert_eq!(reference.outcome, DocLinkOutcome::Ambiguous);
                assert_eq!(
                    reference
                        .candidates
                        .iter()
                        .map(|target| target.module.package_id.as_str())
                        .collect::<Vec<_>>(),
                    ["leaf", "other"]
                );
                assert_eq!(reference.routes.len(), 2);
                assert!(
                    reference
                        .routes
                        .iter()
                        .all(|route| route.position == Some(0)
                            && route.endpoint == (middle.artifacts[0].module.clone(), middle.hash))
                );
            }

            #[test]
            fn doc10_resolver_forwarding_requires_export_and_exact_labels() {
                for exported in [false, true] {
                    let mut app = forwarding_publication(
                        "app",
                        "App",
                        "import middle.module_0 as M;\n::: Leaf leaf spaced\n",
                    );
                    let mut middle = forwarding_publication(
                        "middle",
                        "Middle",
                        if exported {
                            "import leaf.module_0 as L; export L;"
                        } else {
                            "import leaf.module_0 as L;"
                        },
                    );
                    let mut leaf = forwarding_publication("leaf", "Leaf", "");
                    let (registry, workspace, plans, views) =
                        context(&mut [&mut app, &mut middle, &mut leaf]);
                    let producers = inputs(&app, &views[0])
                        .into_iter()
                        .chain(inputs(&middle, &views[1]))
                        .chain(inputs(&leaf, &views[2]))
                        .collect::<Vec<_>>();
                    let inventory = [
                        (&middle.manifest.package, middle.hash, middle.root.as_path()),
                        (&leaf.manifest.package, leaf.hash, leaf.root.as_path()),
                    ];
                    let imports = authenticate_doc_imports(
                        &registry, &workspace, &plans[0], &inventory, &producers,
                    )
                    .unwrap();
                    let allocations = forwarding_allocations(&app, &imports, &[&middle, &leaf]);
                    let attached = doc7_attach(&plans[0]);
                    let parsed = parse_comments(&attached, &[]);
                    let text = &parsed.blocks[0].text;
                    let result = resolve(
                        &parsed,
                        &imports,
                        &allocations,
                        &[
                            occurrence(text, "Leaf", "Leaf"),
                            occurrence(text, "leaf", "leaf"),
                            occurrence(text, "spaced", "Leaf "),
                        ],
                    );
                    assert_eq!(
                        matches!(result.references[0].outcome, DocLinkOutcome::Linked { .. }),
                        exported
                    );
                    for reference in &result.references[usize::from(exported)..] {
                        assert_eq!(reference.outcome, DocLinkOutcome::Unresolved);
                        assert!(reference.candidates.is_empty());
                    }
                }
            }

            #[test]
            fn doc10_resolver_forwarded_missing_inputs_keep_known_candidates_incomplete() {
                for current in [false, true] {
                    let mut app = forwarding_publication(
                        "app",
                        "App",
                        if current {
                            "import middle.module_0 as M; export M;\n::: Leaf\n"
                        } else {
                            "import middle.module_0 as M;\n::: Leaf\n"
                        },
                    );
                    let mut middle = forwarding_publication(
                        "middle",
                        "Leaf",
                        "import leaf.module_0 as L; export L;",
                    );
                    let mut leaf = forwarding_publication("leaf", "Leaf", "");
                    let (registry, workspace, plans, views) =
                        context(&mut [&mut app, &mut middle, &mut leaf]);
                    let producers = inputs(&app, &views[0])
                        .into_iter()
                        .chain(inputs(&middle, &views[1]))
                        .chain(inputs(&leaf, &views[2]))
                        .collect::<Vec<_>>();
                    let inventory = [
                        (&middle.manifest.package, middle.hash, middle.root.as_path()),
                        (&leaf.manifest.package, leaf.hash, leaf.root.as_path()),
                    ];
                    let attached = doc7_attach(&plans[0]);
                    let parsed = parse_comments(&attached, &[]);
                    for missing in 0..3 {
                        let producers = producers
                            .iter()
                            .filter(|(module, _, _)| match missing {
                                1 => module.package_id != "middle",
                                _ => module.package_id != "leaf",
                            })
                            .cloned()
                            .collect::<Vec<_>>();
                        let inventory = if missing == 0 {
                            &inventory[..1]
                        } else {
                            &inventory[..]
                        };
                        let imports = authenticate_doc_imports(
                            &registry, &workspace, &plans[0], inventory, &producers,
                        )
                        .unwrap();
                        let dependencies = if missing == 0 {
                            vec![&middle]
                        } else {
                            vec![&middle, &leaf]
                        };
                        let allocations = forwarding_allocations(&app, &imports, &dependencies);
                        let result = resolve(
                            &parsed,
                            &imports,
                            &allocations,
                            &[occurrence(&parsed.blocks[0].text, "Leaf", "Leaf")],
                        );
                        let reference = &result.references[0];
                        assert_eq!(
                            reference.outcome,
                            if current && missing > 0 {
                                // Stored summaries still establish the current exported namespace.
                                DocLinkOutcome::Ambiguous
                            } else {
                                DocLinkOutcome::Incomplete
                            },
                            "current={current}, missing={missing}"
                        );
                        assert!(
                            reference
                                .candidates
                                .iter()
                                .any(|target| target.module == middle.artifacts[0].module
                                    && target.publication_hash == middle.hash)
                        );
                    }
                }
            }

            fn reasons(warning: &DiagnosticDraft) -> Vec<&str> {
                let V::List(causes) = &warning.details().entries()["documentation.link.causes"]
                else {
                    panic!("causes must be a list")
                };
                causes
                    .iter()
                    .map(|cause| {
                        let V::List(pair) = cause else {
                            panic!("cause pair")
                        };
                        let V::String(reason) = &pair[0] else {
                            panic!("reason")
                        };
                        reason.as_str()
                    })
                    .collect()
            }

            #[test]
            fn doc10_resolver_lookup_exactness_coverage_routes_and_finite_identity() {
                let mut app =
                    publication(&[("dep.module_0.Same", "Exact"), ("local.Other", "Exact")]);
                document(
                    &mut app,
                    "import dep.module_0 as D, dep.module_1 as E, dep.module_0 as D;\n::: Exact exact dep.module_0.Same Foreign Only\n",
                );
                let mut dep = publication(&[
                    ("dep.module_0.Same", "Foreign"),
                    ("dep.module_0.Only", "Only"),
                ]);
                dep.summaries[1].exported_labels[0].label = "Foreign".into();
                dep.manifest.package.package_id = "dep".into();
                dep.manifest.package.package_version = Some("2.0.0".into());
                for (artifact, summary) in dep.artifacts.iter_mut().zip(&mut dep.summaries) {
                    artifact.module.package_id = "dep".into();
                    artifact.module.package_version = Some("2.0.0".into());
                    summary.module = artifact.module.clone();
                    if artifact.module.module_path == "module_1" {
                        artifact.exports[0].fully_qualified_name = "dep.module_1.Other".into();
                        summary.exported_labels[0].owner_fully_qualified_name =
                            "dep.module_1.Other".into();
                    }
                    for export in &mut artifact.exports {
                        export.export_kind = "theorem".into();
                    }
                    summary.exported_symbols = artifact
                        .exports
                        .iter()
                        .map(
                            |export| mizar_artifact::module_summary::ExportedSymbolSummary {
                                origin_id: export.origin_id.clone(),
                                fully_qualified_name: export.fully_qualified_name.clone(),
                                namespace_path: vec![],
                                visibility: "public".into(),
                                declaration_kind: export.export_kind.clone(),
                                source_range: export.source_range,
                                rendered_signature: export.rendered_signature.clone(),
                                interface_fingerprint: export.interface_fingerprint.digest,
                                proof_status: None,
                            },
                        )
                        .collect();
                    summary.refresh_interface_hash().unwrap();
                }
                dep.publish();
                let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
                let all = inputs(&app, &views[0])
                    .into_iter()
                    .chain(inputs(&dep, &views[1]))
                    .collect::<Vec<_>>();
                let inventory = [(&dep.manifest.package, dep.hash, dep.root.as_path())];
                let complete =
                    authenticate_doc_imports(&registry, &workspace, &plans[0], &inventory, &all)
                        .unwrap();
                let partial = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let missing =
                    authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &[]).unwrap();
                assert_eq!(
                    complete.coverage(&app.summaries[0].module, app.hash),
                    DocImportCoverage::Complete
                );
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let text = &parsed.blocks[0].text;
                for (imports, expected) in [
                    (&complete, DocLinkOutcome::Unresolved),
                    (&partial, DocLinkOutcome::Incomplete),
                    (&missing, DocLinkOutcome::Incomplete),
                ] {
                    let allocations = validate(&app, imports, table(&app)).unwrap();
                    let result = resolve(
                        &parsed,
                        imports,
                        &allocations,
                        &[
                            occurrence(text, "Exact", "Exact"),
                            occurrence(text, "exact", "exact"),
                        ],
                    );
                    assert!(matches!(
                        result.references[0].outcome,
                        DocLinkOutcome::Ambiguous
                    ));
                    assert_eq!(result.references[0].candidates.len(), 2);
                    assert_eq!(result.references[1].outcome, expected);
                }
                let mut supplied = table(&app);
                let mut dependency_pages = table(&dep).pages;
                for page in &mut dependency_pages {
                    page.path = format!("dep/{}", page.path);
                }
                supplied.pages.extend(dependency_pages);
                let allocations = validate(&app, &complete, supplied).unwrap();
                let mut fqn = occurrence(text, "dep.module_0.Same", "dep.module_0.Same");
                fqn.classification = DocReferenceClassification::Fqn;
                let result = resolve(
                    &parsed,
                    &complete,
                    &allocations,
                    &[
                        occurrence(text, "Only", "Only"),
                        occurrence(text, "Foreign", "Foreign"),
                        fqn.clone(),
                    ],
                );
                assert!(matches!(
                    result.references[0].outcome,
                    DocLinkOutcome::Linked { .. }
                ));
                assert_eq!(result.references[0].candidates.len(), 1);
                assert_eq!(
                    result.references[0]
                        .routes
                        .iter()
                        .map(|route| route.position)
                        .collect::<Vec<_>>(),
                    [Some(0), Some(2)]
                );
                assert!(matches!(
                    result.references[1].outcome,
                    DocLinkOutcome::Ambiguous
                ));
                assert_eq!(result.references[1].candidates.len(), 2);
                assert_eq!(
                    result.references[1]
                        .routes
                        .iter()
                        .map(|route| route.position)
                        .collect::<Vec<_>>(),
                    [Some(0), Some(1), Some(2)]
                );
                let encoded_module = |index: usize| {
                    let module = &dep.artifacts[index].module;
                    V::List(vec![
                        V::String("dep".into()),
                        V::List(vec![V::String("2.0.0".into())]),
                        V::List(
                            module
                                .lockfile_identity
                                .iter()
                                .cloned()
                                .map(V::String)
                                .collect(),
                        ),
                        V::String(format!("module_{index}")),
                        V::String(module.language_edition.clone()),
                    ])
                };
                let encoded_candidate = |index: usize| {
                    V::List(vec![
                        V::String(dep.hash.to_lower_hex()),
                        encoded_module(index),
                        V::String(dep.artifacts[index].exports[0].origin_id.clone()),
                        V::String(dep.artifacts[index].exports[0].fully_qualified_name.clone()),
                    ])
                };
                let warning = reference_warnings(&result)[0];
                assert_eq!(
                    warning.details().entries()["documentation.link.candidates"],
                    V::List(vec![encoded_candidate(0), encoded_candidate(1)])
                );
                assert_eq!(
                    warning.details().entries()["documentation.link.routes"],
                    V::List(
                        [0usize, 1, 0]
                            .into_iter()
                            .enumerate()
                            .map(|(position, index)| V::List(vec![
                                encoded_candidate(index),
                                V::String("import".into()),
                                V::List(vec![V::String(position.to_string())]),
                                V::List(vec![
                                    V::String(dep.hash.to_lower_hex()),
                                    encoded_module(index)
                                ])
                            ]))
                            .collect()
                    )
                );
                assert!(matches!(
                    result.references[2].outcome,
                    DocLinkOutcome::Ambiguous
                ));
                assert_eq!(
                    result.references[2].candidates[0]
                        .module
                        .package_version
                        .as_deref(),
                    Some("1.0.0-test")
                );
                assert_eq!(
                    result.references[2].candidates[1]
                        .module
                        .package_version
                        .as_deref(),
                    Some("2.0.0")
                );
                assert_eq!(
                    result.references[2].candidates[1].publication_hash,
                    dep.hash
                );
                let allocations = validate(&app, &partial, table(&app)).unwrap();
                let finite = resolve(&parsed, &partial, &allocations, &[fqn]);
                assert_eq!(finite.references[0].outcome, DocLinkOutcome::Incomplete);
                assert_eq!(finite.references[0].candidates.len(), 1);
                let missing_summary = &mut dep.manifest.modules[1];
                missing_summary.module_summary_file = None;
                missing_summary.module_summary_hash = None;
                missing_summary.module_summary_interface_hash = None;
                dep.hash = write_manifest_file(&dep.root, &dep.manifest)
                    .unwrap()
                    .artifact_hash;
                let known = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[(&dep.manifest.package, dep.hash, &dep.root)],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let allocations = validate(&app, &known, table(&app)).unwrap();
                let partial = resolve(
                    &parsed,
                    &known,
                    &allocations,
                    &[occurrence(text, "Foreign", "Foreign")],
                );
                assert_eq!(partial.references[0].outcome, DocLinkOutcome::Incomplete);
                assert_eq!(partial.references[0].candidates.len(), 1);
                assert_eq!(partial.references[0].routes.len(), 2);
                // A complete empty import vector proves absence; an unavailable vector does not.
                let mut empty = publication(&[("unique.Local", "Local")]);
                document(&mut empty, "::: Local Missing\n");
                let (registry, workspace, plans, views) = context(&mut [&mut empty]);
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                for producers in [inputs(&empty, &views[0]), vec![]] {
                    let imports =
                        authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &producers)
                            .unwrap();
                    let allocations = validate(&empty, &imports, table(&empty)).unwrap();
                    let result = resolve(
                        &parsed,
                        &imports,
                        &allocations,
                        &[
                            occurrence(&parsed.blocks[0].text, "Local", "Local"),
                            occurrence(&parsed.blocks[0].text, "Missing", "Missing"),
                        ],
                    );
                    assert!(matches!(
                        result.references[0].outcome,
                        DocLinkOutcome::Linked { .. }
                    ));
                    assert_eq!(
                        result.references[1].outcome,
                        if producers.is_empty() {
                            DocLinkOutcome::Incomplete
                        } else {
                            DocLinkOutcome::Unresolved
                        }
                    );
                }
            }

            #[test]
            fn doc10_resolver_occurrences_preserve_spelling_maps_identity_and_exclusions() {
                let mut app = publication(&[("local.FQN", "Exact")]);
                document(
                    &mut app,
                    "::: [visible](Ex&#97;ct) `Exact` `x + y` https://example.test Unknown\n::: Un\n::: known Unknown\n:::\n::: @see Exact\n:::\n::: @see\n",
                );
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let allocations = validate(&app, &imports, table(&app)).unwrap();
                let source = &app.frontend[0].source;
                let loaded = mizar_session::LoadedSource {
                    source_id: source.source_id,
                    package_id: source.package_id.clone(),
                    module_path: source.module_path.clone(),
                    normalized_path: source.normalized_path.clone(),
                    text: source.source_text.clone(),
                    source_hash: source.source_hash,
                    edition: source.edition.clone(),
                    origin: source.origin.clone(),
                    line_map: source.line_map.clone(),
                    loading_map: source.loading_map.clone(),
                    generated_anchor: source.generated_anchor.clone(),
                };
                let attached =
                    attach_comments(&plans[0], &app.summaries[0].module, Some(&loaded)).unwrap();
                let mut parsed = parse_comments(&attached, &[]);
                let text = &parsed.blocks[0].text;
                let explicit = occurrence(text, "Ex&#97;ct", "Exact");
                let mut code = occurrence(text, "`Exact`", "Exact");
                code.form = DocReferenceForm::Code;
                code.destination_ranges =
                    std::iter::once(code.range.start + 1..code.range.end - 1).collect();
                let mut expression = occurrence(text, "x + y", "x + y");
                expression.form = DocReferenceForm::Code;
                expression.classification = DocReferenceClassification::Ordinary;
                let mut external = occurrence(text, "https://example.test", "https://example.test");
                external.classification = DocReferenceClassification::External;
                let see_start = text.find("@see Exact").unwrap() + 5;
                let mut see = occurrence(text, "Exact", "Exact");
                see.range = see_start..see_start + 5;
                see.destination_ranges = vec![see.range.clone()];
                see.form = DocReferenceForm::See;
                let mut missing_slot = see.clone();
                missing_slot.range = text.len() - 1..text.len() - 1;
                missing_slot.destination_ranges.clear();
                missing_slot.interpreted = None;
                missing_slot.classification = DocReferenceClassification::Unavailable;
                let mut unknown = occurrence(text, "Unknown", "Unknown");
                unknown.destination_ranges = vec![
                    unknown.range.start..unknown.range.start + 2,
                    unknown.range.start + 4..unknown.range.end,
                ];
                let mut coincident = unknown.clone();
                coincident.form = DocReferenceForm::Code;
                let occurrences = [
                    explicit.clone(),
                    code,
                    expression,
                    external,
                    see,
                    missing_slot,
                    unknown.clone(),
                    coincident,
                ];
                let result = resolve(&parsed, &imports, &allocations, &occurrences);
                assert!(
                    result.references[..2].iter().all(|reference| matches!(
                        reference.outcome,
                        DocLinkOutcome::Linked { .. }
                    ))
                );
                assert_eq!(result.references[0].occurrence, explicit);
                assert!(matches!(
                    result.references[2].outcome,
                    DocLinkOutcome::Excluded
                ));
                assert_eq!(
                    result.references[3].outcome,
                    DocLinkOutcome::Linked {
                        href: "https://example.test".into()
                    }
                );
                assert!(matches!(
                    result.references[4].outcome,
                    DocLinkOutcome::Linked { .. }
                ));
                assert!(matches!(
                    result.references[5].outcome,
                    DocLinkOutcome::Excluded
                ));
                let warnings = reference_warnings(&result);
                assert_eq!(warnings.len(), 2);
                let unknown_start = loaded.text.find("Unknown").unwrap();
                assert!(matches!(
                    warnings[0].primary_location(),
                    DiagnosticPrimaryLocation::Span(span)
                        if span.range() == mizar_session::SourceRange {
                            source_id: loaded.source_id,
                            start: unknown_start,
                            end: unknown_start + 2,
                        }
                ));
                assert_eq!(
                    warnings[0]
                        .secondary_spans()
                        .iter()
                        .map(|span| span.range())
                        .collect::<Vec<_>>(),
                    [mizar_session::SourceRange {
                        source_id: loaded.source_id,
                        start: unknown_start + 4,
                        end: unknown_start + "Unknown".len(),
                    }]
                );
                assert_eq!(
                    warnings[0].primary_location(),
                    warnings[1].primary_location()
                );
                assert_ne!(warnings[0].details(), warnings[1].details());
                let mut gap = occurrence(text, "Un\nknown Unknown", "Unknown");
                gap.destination_ranges = vec![
                    gap.range.start..gap.range.start + "Un\nknown".len(),
                    gap.range.end - "Unknown".len()..gap.range.end,
                ];
                let result = resolve(&parsed, &imports, &allocations, std::slice::from_ref(&gap));
                let warning = reference_warnings(&result)[0];
                let later_unknown_start =
                    loaded.text.find("known Unknown").unwrap() + "known ".len();
                assert!(matches!(
                    warning.primary_location(),
                    DiagnosticPrimaryLocation::Span(span)
                        if span.range() == mizar_session::SourceRange {
                            source_id: loaded.source_id,
                            start: later_unknown_start,
                            end: later_unknown_start + "Unknown".len(),
                        }
                ));
                let gap_start = loaded.text.find("Un\n").unwrap();
                let continuation_start =
                    loaded.text.find("::: known Unknown\n").unwrap() + "::: ".len();
                let gap_spans = [
                    mizar_session::SourceRange {
                        source_id: loaded.source_id,
                        start: gap_start,
                        end: gap_start + "Un\n".len(),
                    },
                    mizar_session::SourceRange {
                        source_id: loaded.source_id,
                        start: continuation_start,
                        end: continuation_start + "known".len(),
                    },
                ];
                assert_eq!(
                    warning
                        .secondary_spans()
                        .iter()
                        .map(|span| span.range())
                        .collect::<Vec<_>>(),
                    gap_spans
                );
                gap.destination_ranges.pop();
                let result = resolve(&parsed, &imports, &allocations, &[gap]);
                let warning = reference_warnings(&result)[0];
                assert!(matches!(
                    warning.primary_location(),
                    DiagnosticPrimaryLocation::Documentation {
                        block_ordinal: 0,
                        ..
                    }
                ));
                assert_eq!(
                    warning
                        .secondary_spans()
                        .iter()
                        .map(|span| span.range())
                        .collect::<Vec<_>>(),
                    gap_spans
                );
                parsed.blocks[0].source_map.clear();
                let unmapped = resolve(
                    &parsed,
                    &imports,
                    &allocations,
                    std::slice::from_ref(&unknown),
                );
                assert!(matches!(
                    reference_warnings(&unmapped)[0].primary_location(),
                    DiagnosticPrimaryLocation::Documentation {
                        block_ordinal: 0,
                        ..
                    }
                ));
                parsed.blocks[0].fallback = true;
                assert!(
                    reference_warnings(&resolve(&parsed, &imports, &allocations, &[unknown]))
                        .is_empty()
                );
            }

            #[test]
            fn doc10_resolver_destinations_sections_and_ambiguity_precedence() {
                let mut app = publication(&[("m.é%#", "Exact"), ("other.FQN", "Exact")]);
                document(&mut app, "::: m.é%# Exact §20.5.1 §absent\n");
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let text = &parsed.blocks[0].text;
                let mut fqn = occurrence(text, "m.é%#", "m.é%#");
                fqn.classification = DocReferenceClassification::Fqn;
                let mut section = occurrence(text, "§20.5.1", "§20.5.1");
                section.classification = DocReferenceClassification::Section;
                let mut absent = occurrence(text, "§absent", "§absent");
                absent.classification = DocReferenceClassification::Section;
                let mut original = table(&app);
                original.pages[0].path = "p/é%#.html".into();
                original.pages[0].items[0].alias = Some("Exact".into());
                original.pages[0].section_ids.push("sec-20-5-1".into());
                original.sections = Some(DocSectionIndex {
                    version: VERSION.into(),
                    coverage: DocImportCoverage::Complete,
                    sections: vec![DocSectionAllocation {
                        id: "§20.5.1".into(),
                        path: original.pages[0].path.clone(),
                        fragment: "sec-20-5-1".into(),
                    }],
                });
                let valid = validate(&app, &imports, original.clone()).unwrap();
                let result = resolve(
                    &parsed,
                    &imports,
                    &valid,
                    &[fqn.clone(), section.clone(), absent.clone()],
                );
                assert_eq!(
                    result.references[0].outcome,
                    DocLinkOutcome::Linked {
                        href: "p/%C3%A9%25%23.html#m.%C3%A9%25%23".into()
                    }
                );
                assert_eq!(
                    result.references[1].outcome,
                    DocLinkOutcome::Linked {
                        href: "p/%C3%A9%25%23.html#sec-20-5-1".into()
                    }
                );
                assert_eq!(reasons(reference_warnings(&result)[0]), ["section_absent"]);
                assert!(item(&valid, &app, 0).unwrap().2.is_none());
                for mutation in 0..3 {
                    let mut supplied = original.clone();
                    let reason = match mutation {
                        0 => {
                            supplied.pages.remove(0);
                            supplied.sections = None;
                            "page_unavailable"
                        }
                        1 => {
                            supplied.pages[0].items[0].label = None;
                            "label_unavailable"
                        }
                        _ => {
                            supplied.pages[0].section_ids.push("m.é%#".into());
                            "anchor_collision"
                        }
                    };
                    let valid = validate(&app, &imports, supplied).unwrap();
                    let result = resolve(
                        &parsed,
                        &imports,
                        &valid,
                        &[fqn.clone(), occurrence(text, "Exact", "Exact")],
                    );
                    assert_eq!(result.references[0].outcome, DocLinkOutcome::Incomplete);
                    assert!(reasons(reference_warnings(&result)[0]).contains(&reason));
                    assert_eq!(result.references[1].outcome, DocLinkOutcome::Ambiguous);
                }
                let mut colliding = original.clone();
                colliding.pages.push(colliding.pages[0].clone());
                assert!(matches!(
                    validate(&app, &imports, colliding),
                    Err(DocBuildError::Binding(_))
                ));
                let mut combined = original.clone();
                combined.coverage = DocImportCoverage::Incomplete;
                combined.pages[0].items[0].label = None;
                combined.pages[0].section_ids.push("m.é%#".into());
                let combined = validate(&app, &imports, combined).unwrap();
                let result = resolve(&parsed, &imports, &combined, std::slice::from_ref(&fqn));
                let module = &app.summaries[0].module;
                let affected = V::List(vec![
                    V::String(app.hash.to_lower_hex()),
                    V::List(vec![
                        V::String(module.package_id.clone()),
                        V::List(
                            module
                                .package_version
                                .iter()
                                .cloned()
                                .map(V::String)
                                .collect(),
                        ),
                        V::List(
                            module
                                .lockfile_identity
                                .iter()
                                .cloned()
                                .map(V::String)
                                .collect(),
                        ),
                        V::String(module.module_path.clone()),
                        V::String(module.language_edition.clone()),
                    ]),
                    V::List(vec![
                        V::String("item".into()),
                        V::String(app.artifacts[0].exports[0].origin_id.clone()),
                        V::String("m.é%#".into()),
                    ]),
                ]);
                assert_eq!(
                    reference_warnings(&result)[0].details().entries()["documentation.link.causes"],
                    V::List(
                        ["anchor_collision", "label_unavailable", "page_unavailable"]
                            .into_iter()
                            .map(|reason| V::List(vec![V::String(reason.into()), affected.clone()]))
                            .collect()
                    )
                );
                for coverage in [
                    None,
                    Some(DocImportCoverage::Incomplete),
                    Some(DocImportCoverage::Complete),
                ] {
                    let mut supplied = original.clone();
                    match coverage {
                        None => supplied.sections = None,
                        Some(state) => {
                            let sections = supplied.sections.as_mut().unwrap();
                            sections.coverage = state;
                            sections.sections.clear();
                        }
                    }
                    let valid = validate(&app, &imports, supplied).unwrap();
                    let result = resolve(&parsed, &imports, &valid, std::slice::from_ref(&section));
                    assert_eq!(
                        result.references[0].outcome,
                        if coverage == Some(DocImportCoverage::Complete) {
                            DocLinkOutcome::Unresolved
                        } else {
                            DocLinkOutcome::Incomplete
                        }
                    );
                }
                let citations = authenticate_doc_direct_by(&imports, &[]).unwrap();
                assert!(matches!(
                    resolve_doc_links(
                        &parsed,
                        &imports,
                        &citations,
                        &valid,
                        "wrong-version",
                        &[section]
                    ),
                    Err(DocBuildError::Binding(_))
                ));
            }

            #[test]
            fn doc10_resolver_used_by_direct_order_occurrences_and_independent_coverage() {
                let mut app = theorem_publication(
                    "app",
                    [
                        "::: T\nimport dep.module_0 as D; theorem T: thesis by T, T, D, N;",
                        "theorem T: thesis by T;",
                    ],
                );
                let mut non_theorem = app.artifacts[0].exports[0].clone();
                non_theorem.export_kind = "functor".into();
                non_theorem.origin_id = "N".into();
                non_theorem.fully_qualified_name = "app::module_0::N".into();
                app.artifacts[0].exports.push(non_theorem);
                app.publish();
                let mut dep = theorem_publication(
                    "dep",
                    ["theorem T: thesis by U;", "theorem T: thesis by U;"],
                );
                let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
                let all = inputs(&app, &views[0])
                    .into_iter()
                    .chain(inputs(&dep, &views[1]))
                    .collect::<Vec<_>>();
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[(&dep.manifest.package, dep.hash, &dep.root)],
                    &all,
                )
                .unwrap();
                let own = DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0)));
                let projections = [
                    citation_projection(
                        &app,
                        0,
                        vec![
                            own.clone(),
                            own.clone(),
                            DirectByTarget::Theorem(Box::new(theorem_endpoint(&dep, 0))),
                            DirectByTarget::NonTheorem,
                        ],
                    ),
                    citation_projection(&app, 1, vec![own.clone()]),
                    citation_projection(&dep, 0, vec![own]),
                    citation_projection(
                        &dep,
                        1,
                        vec![DirectByTarget::Theorem(Box::new(theorem_endpoint(&dep, 0)))],
                    ),
                ];
                let allocations = validate(&app, &imports, table(&app)).unwrap();
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let complete =
                    authenticate_doc_direct_by(&imports, &projections.iter().collect::<Vec<_>>())
                        .unwrap();
                let result = used_by_output::checked(&parsed, &imports, &complete, &allocations);
                let (fragments, _) = mizar_doc::render::used_by_fragments(
                    &parsed,
                    &imports,
                    &complete,
                    &allocations,
                    VERSION,
                )
                .unwrap();
                let positions = ["app::module_0::T</", "app::module_1::T</", "dep::module_0::T</"]
                    .map(|identity| fragments[0].find(identity).unwrap());
                assert!(positions[0] < positions[1] && positions[1] < positions[2]);
                let used = result
                    .used_by
                    .iter()
                    .find(|used| used.target.export == app.artifacts[0].exports[0])
                    .unwrap();
                assert!(
                    result.used_by.iter().all(|entry| entry.target.export.export_kind == "theorem")
                );
                assert!(
                    !used.citing.iter().any(|target| target.export == dep.artifacts[1].exports[0])
                );
                assert!(used.available);
                assert_eq!(used.closure_coverage, DocImportCoverage::Complete);
                assert_eq!(used.citation_coverage, DocImportCoverage::Complete);
                assert_eq!(
                    used.citing
                        .iter()
                        .map(|target| (
                            target.module.package_id.as_str(),
                            target.module.module_path.as_str()
                        ))
                        .collect::<Vec<_>>(),
                    [
                        ("app", "module_0"),
                        ("app", "module_1"),
                        ("dep", "module_0")
                    ]
                );
                assert_eq!(used.occurrences.len(), 4);
                assert_eq!(
                    used.occurrences
                        .iter()
                        .filter(|edge| edge.citing == projections[0].occurrences()[0].citing)
                        .count(),
                    2
                );
                assert_eq!(
                    complete.producers()[0].occurrences(),
                    projections[0].occurrences()
                );
                let reversed = authenticate_doc_direct_by(
                    &imports,
                    &projections.iter().rev().collect::<Vec<_>>(),
                )
                .unwrap();
                assert_eq!(
                    result.used_by,
                    used_by_output::checked(&parsed, &imports, &reversed, &allocations).used_by
                );
                for producers in [vec![], vec![&projections[0]]] {
                    let citations = authenticate_doc_direct_by(&imports, &producers).unwrap();
                    let result =
                        used_by_output::checked(&parsed, &imports, &citations, &allocations);
                    let used = &result.used_by[0];
                    assert!(!used.available);
                    assert_eq!(used.closure_coverage, DocImportCoverage::Complete);
                    assert_ne!(used.citation_coverage, DocImportCoverage::Complete);
                    assert!(result.warnings.iter().any(|warning| {
                        reasons(warning)
                            .iter()
                            .any(|reason| reason.starts_with("citations_"))
                    }));
                }
                let unmapped = citation_projection(
                    &app,
                    0,
                    vec![
                        DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0))),
                        DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0))),
                        DirectByTarget::Unmapped,
                        DirectByTarget::NonTheorem,
                    ],
                );
                let citations = authenticate_doc_direct_by(
                    &imports,
                    &[&unmapped, &projections[1], &projections[2], &projections[3]],
                )
                .unwrap();
                let result = used_by_output::checked(&parsed, &imports, &citations, &allocations);
                assert!(!result.used_by[0].available);
                assert_eq!(result.used_by[0].occurrences.len(), 4);
                let warning = result
                    .warnings
                    .iter()
                    .find(|warning| reasons(warning).contains(&"citation_endpoint_unmapped"))
                    .unwrap();
                assert_eq!(
                    reasons(warning),
                    ["citation_endpoint_unmapped", "citations_partial"]
                );
                let V::List(coverage) =
                    &warning.details().entries()["documentation.link.citation_coverage"]
                else {
                    panic!("coverage")
                };
                assert_eq!(coverage[0], V::String("complete".into()));
                assert_eq!(coverage[2], V::String("incomplete".into()));
                let V::List(examined) = &coverage[3] else {
                    panic!("examined")
                };
                assert_eq!(examined.len(), 4);
                assert!(matches!(
                    warning.primary_location(),
                    DiagnosticPrimaryLocation::DocumentationScope { .. }
                ));
                let missing_imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[(&dep.manifest.package, dep.hash, &dep.root)],
                    &[],
                )
                .unwrap();
                let citations = authenticate_doc_direct_by(
                    &missing_imports,
                    &projections.iter().collect::<Vec<_>>(),
                )
                .unwrap();
                let allocations = validate(&app, &missing_imports, table(&app)).unwrap();
                let result =
                    used_by_output::checked(&parsed, &missing_imports, &citations, &allocations);
                assert_eq!(
                    result.used_by[0].closure_coverage,
                    DocImportCoverage::Unavailable
                );
                assert_eq!(
                    result.used_by[0].citation_coverage,
                    DocImportCoverage::Complete
                );
                assert!(!result.used_by[0].available);
                let mut empty = theorem_publication(
                    "empty",
                    [
                        "::: @see T\n::: [T](T)\ntheorem T: thesis;",
                        "theorem T: thesis;",
                    ],
                );
                let (registry, workspace, plans, views) = context(&mut [&mut empty]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&empty, &views[0]),
                )
                .unwrap();
                let projections = [
                    citation_projection(&empty, 0, vec![]),
                    citation_projection(&empty, 1, vec![]),
                ];
                let citations =
                    authenticate_doc_direct_by(&imports, &[&projections[0], &projections[1]])
                        .unwrap();
                let allocations = validate(&empty, &imports, table(&empty)).unwrap();
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let result = used_by_output::checked(&parsed, &imports, &citations, &allocations);
                assert!(result.used_by.iter().all(|used| used.available
                    && used.citing.is_empty()
                    && used.occurrences.is_empty()));
                assert!(!empty.artifacts[0].proof_witnesses.is_empty());

                let source = "theorem T: thesis proof thus thesis by T; thus thesis by T; end; theorem U: thesis by T;";
                let mut app = theorem_publication("app", [source, "theorem T: thesis;"]);
                let lexical = mizar_lexer::preprocess_source_for_lexing(source).lexical_text;
                let second_start = lexical.find("theorem U").unwrap() as u64;
                let mut second = app.artifacts[0].exports[0].clone();
                second.origin_id.push_str("-second");
                second.fully_qualified_name = "app::module_0::U".into();
                second.source_range.start_byte = second_start;
                app.artifacts[0].exports[0].source_range.end_byte = second_start;
                app.artifacts[0].exports.push(second);
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let frontend = &app.frontend[0];
                let mut captured = app.artifacts[0].clone();
                captured.provenance.captured_source = Some((
                    frontend.source.source_id,
                    frontend.source.origin.clone(),
                    frontend.source.source_hash,
                ));
                let projected = project_frontend_direct_by(
                    frontend,
                    &captured,
                    app.hash,
                    |id| {
                        let start = frontend.ast.as_ref()?.node(id)?.range.start as u64;
                        captured
                            .exports
                            .iter()
                            .find(|export| export.source_range.start_byte == start)
                            .cloned()
                    },
                    |_, _| DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0))),
                )
                .unwrap();
                assert_eq!(
                    projected
                        .occurrences()
                        .iter()
                        .map(|edge| (
                            edge.citing
                                .as_ref()
                                .unwrap()
                                .export
                                .fully_qualified_name
                                .as_str(),
                            edge.by_ordinal,
                        ))
                        .collect::<Vec<_>>(),
                    [
                        ("app::module_0::T", 0),
                        ("app::module_0::T", 1),
                        ("app::module_0::U", 0),
                    ]
                );
                let other = citation_projection(&app, 1, vec![]);
                let allocations = validate(&app, &imports, table(&app)).unwrap();
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                for producers in [vec![&projected, &other], vec![&other, &projected]] {
                    let citations = authenticate_doc_direct_by(&imports, &producers).unwrap();
                    let result =
                        used_by_output::checked(&parsed, &imports, &citations, &allocations);
                    let used = result
                        .used_by
                        .iter()
                        .find(|used| used.target.export == app.artifacts[0].exports[0])
                        .unwrap();
                    assert!(used.available);
                    assert_eq!(used.occurrences, projected.occurrences());
                }
            }

            #[test]
            fn doc10_resolver_diagnostics_exact_details_and_product_refusal() {
                let mut app = publication(&[("one.FQN", "Exact"), ("two.FQN", "Exact")]);
                for export in &mut app.artifacts[0].exports {
                    export.export_kind = "theorem".into();
                }
                for label in &mut app.summaries[0].exported_labels {
                    label.target_kind = "theorem".into();
                }
                document(&mut app, "::: Missing Exact Unknown\n");
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let allocations = validate(&app, &imports, table(&app)).unwrap();
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let text = &parsed.blocks[0].text;
                let mut unknown = occurrence(text, "Unknown", "Unknown");
                unknown.classification = DocReferenceClassification::Unavailable;
                unknown.interpreted = None;
                let result = resolve(
                    &parsed,
                    &imports,
                    &allocations,
                    &[
                        occurrence(text, "Missing", "Missing"),
                        occurrence(text, "Exact", "Exact"),
                        unknown,
                    ],
                );
                let warnings = reference_warnings(&result);
                assert_eq!(
                    warnings
                        .iter()
                        .map(|warning| warning.code().to_string())
                        .collect::<Vec<_>>(),
                    ["W0412", "W0413", "W0412"]
                );
                for (warning, reason) in warnings.iter().zip([
                    "target_absent",
                    "multiple_targets",
                    "classification_unavailable",
                ]) {
                    assert_eq!(reasons(warning), [reason]);
                    assert_eq!(
                        warning
                            .details()
                            .entries()
                            .keys()
                            .map(String::as_str)
                            .collect::<Vec<_>>(),
                        [
                            "documentation.link.candidates",
                            "documentation.link.causes",
                            "documentation.link.citation_coverage",
                            "documentation.link.reference",
                            "documentation.link.routes",
                            "documentation.link.section_version",
                            "documentation.link.subject"
                        ]
                    );
                    assert!(matches!(
                        warning.primary_location(),
                        DiagnosticPrimaryLocation::Documentation {
                            block_ordinal: 0,
                            ..
                        }
                    ));
                    let descriptor = mizar_diagnostics::registry::DiagnosticRegistry::builtin()
                        .lookup(warning.code())
                        .unwrap();
                    assert_eq!(
                        descriptor.default_severity,
                        mizar_diagnostics::registry::DiagnosticSeverity::Warning
                    );
                    assert_eq!(descriptor.semantic_name, warning.stable_detail_key());
                }
                let V::List(subject) =
                    &warnings[0].details().entries()["documentation.link.subject"]
                else {
                    panic!("subject")
                };
                assert_eq!(subject[0], V::String(app.hash.to_lower_hex()));
                assert_eq!(subject[3], V::String("reference".into()));
                assert_eq!(
                    subject[4],
                    V::List(vec![
                        V::String("0".into()),
                        V::String("0".into()),
                        V::String("7".into()),
                        V::String("explicit".into())
                    ])
                );
                assert_eq!(
                    warnings[0].details().entries()["documentation.link.reference"],
                    V::List(vec![
                        V::String("Missing".into()),
                        V::List(vec![V::String("Missing".into())])
                    ])
                );
                let missing =
                    authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &[]).unwrap();
                let mut unavailable = table(&app);
                unavailable.coverage = DocImportCoverage::Incomplete;
                let unavailable = validate(&app, &missing, unavailable).unwrap();
                let result = resolve(
                    &parsed,
                    &missing,
                    &unavailable,
                    &[occurrence(text, "Missing", "Missing")],
                );
                assert_eq!(reference_warnings(&result)[0].code().to_string(), "W0414");
                assert_eq!(
                    reasons(reference_warnings(&result)[0]),
                    ["imports_unavailable"]
                );
                let modules = app
                    .summaries
                    .iter()
                    .map(|summary| {
                        let module = &summary.module;
                        V::List(vec![
                            V::String(module.package_id.clone()),
                            V::List(
                                module
                                    .package_version
                                    .iter()
                                    .cloned()
                                    .map(V::String)
                                    .collect(),
                            ),
                            V::List(
                                module
                                    .lockfile_identity
                                    .iter()
                                    .cloned()
                                    .map(V::String)
                                    .collect(),
                            ),
                            V::String(module.module_path.clone()),
                            V::String(module.language_edition.clone()),
                        ])
                    })
                    .collect::<Vec<_>>();
                let module_target = V::List(vec![V::String("module".into())]);
                let expected_subjects = [
                    ("module_page", module_target.clone()),
                    ("section_index", module_target.clone()),
                ]
                .into_iter()
                .chain(app.artifacts[0].exports.iter().map(|export| {
                    (
                        "used_by",
                        V::List(vec![
                            V::String("item".into()),
                            V::String(export.origin_id.clone()),
                            V::String(export.fully_qualified_name.clone()),
                        ]),
                    )
                }))
                .map(|(scope, target)| {
                    V::List(vec![
                        V::String(app.hash.to_lower_hex()),
                        modules[0].clone(),
                        target,
                        V::String(scope.into()),
                        V::List(vec![]),
                    ])
                })
                .collect::<Vec<_>>();
                let scope_warnings = result
                    .warnings
                    .iter()
                    .filter(|warning| {
                        matches!(
                            warning.primary_location(),
                            DiagnosticPrimaryLocation::DocumentationScope { .. }
                        )
                    })
                    .collect::<Vec<_>>();
                assert_eq!(
                    scope_warnings
                        .iter()
                        .map(
                            |warning| warning.details().entries()["documentation.link.subject"]
                                .clone()
                        )
                        .collect::<Vec<_>>(),
                    expected_subjects
                );
                let module = &app.summaries[0].module;
                let location = DiagnosticPrimaryLocation::DocumentationScope {
                    publication_hash: app.hash,
                    package_id: module.package_id.clone(),
                    package_version: module.package_version.clone(),
                    lockfile_identity: module.lockfile_identity.clone(),
                    module_path: module.module_path.clone(),
                    language_edition: module.language_edition.clone(),
                };
                for (index, warning) in scope_warnings.iter().enumerate() {
                    assert_eq!(warning.primary_location(), &location);
                    assert_eq!(warning.code().to_string(), "W0414");
                    for key in ["reference", "candidates", "routes"] {
                        assert_eq!(
                            warning.details().entries()[&format!("documentation.link.{key}")],
                            V::List(vec![])
                        );
                    }
                    assert_eq!(
                        warning.details().entries()["documentation.link.section_version"],
                        V::List(if index == 1 {
                            vec![V::String(VERSION.into())]
                        } else {
                            vec![]
                        })
                    );
                    let affected = V::List(vec![
                        V::String(app.hash.to_lower_hex()),
                        modules[0].clone(),
                        module_target.clone(),
                    ]);
                    let causes = match index {
                        0 => vec![V::List(vec![
                            V::String("page_unavailable".into()),
                            affected,
                        ])],
                        1 => vec![
                            V::List(vec![V::String("page_unavailable".into()), V::List(vec![])]),
                            V::List(vec![
                                V::String("sections_unavailable".into()),
                                V::List(vec![]),
                            ]),
                        ],
                        _ => modules
                            .iter()
                            .map(|module| {
                                V::List(vec![
                                    V::String("citations_unavailable".into()),
                                    V::List(vec![
                                        V::String(app.hash.to_lower_hex()),
                                        module.clone(),
                                        module_target.clone(),
                                    ]),
                                ])
                            })
                            .chain(std::iter::once(V::List(vec![
                                V::String("closure_unavailable".into()),
                                V::List(vec![]),
                            ])))
                            .collect(),
                    };
                    assert_eq!(
                        warning.details().entries()["documentation.link.causes"],
                        V::List(causes)
                    );
                    assert_eq!(
                        warning.details().entries()["documentation.link.citation_coverage"],
                        V::List(if index < 2 {
                            vec![]
                        } else {
                            vec![
                                V::String("unavailable".into()),
                                V::List(
                                    modules
                                        .iter()
                                        .map(|module| {
                                            V::List(vec![
                                                V::String(app.hash.to_lower_hex()),
                                                module.clone(),
                                            ])
                                        })
                                        .collect(),
                                ),
                                V::String("unavailable".into()),
                                V::List(vec![]),
                            ]
                        })
                    );
                }
                let citations = authenticate_doc_direct_by(&imports, &[]).unwrap();
                let mut changed = plans[0].clone();
                changed
                    .index
                    .modules
                    .get_mut(&app.summaries[0].module)
                    .unwrap()
                    .comment_projection = mizar_artifact::store::CanonicalJson::Null;
                let changed_attachments = doc7_attach(&changed);
                let changed_parsed = parse_comments(&changed_attachments, &[]);
                assert!(matches!(
                    resolve_doc_links(
                        &changed_parsed,
                        &imports,
                        &citations,
                        &allocations,
                        VERSION,
                        &[]
                    ),
                    Err(DocBuildError::Binding(_))
                ));
                let mut mismatched = doc7_attach(&plans[0]);
                mismatched.module = &app.summaries[1].module;
                let mismatched_parsed = parse_comments(&mismatched, &[]);
                assert!(matches!(
                    resolve_doc_links(
                        &mismatched_parsed,
                        &imports,
                        &citations,
                        &allocations,
                        VERSION,
                        &[]
                    ),
                    Err(DocBuildError::Binding(_))
                ));
                let foreign = publication(&[("different.FQN", "Other")]);
                let mut foreign = foreign;
                let foreign_imports = authenticated(&mut foreign);
                let foreign_citations = authenticate_doc_direct_by(&foreign_imports, &[]).unwrap();
                assert!(matches!(
                    resolve_doc_links(
                        &parsed,
                        &imports,
                        &foreign_citations,
                        &allocations,
                        VERSION,
                        &[]
                    ),
                    Err(DocBuildError::Binding(_))
                ));
            }

            mod used_by_output {
                use super::*;
                use mizar_doc::render::{used_by_fragments, used_by_template_fragments};

                const UNAVAILABLE: &str =
                    "<p>Used by: unavailable (coverage is incomplete or unavailable).</p>\n";

                pub(super) fn checked(
                    parsed: &ParsedComments<'_, '_>,
                    imports: &AuthenticatedDocImports,
                    citations: &AuthenticatedDocDirectBy,
                    allocations: &ValidatedDocAllocations,
                ) -> ResolvedDocLinks {
                    let before = format!("{parsed:?}{imports:?}{citations:?}{allocations:?}");
                    let lower =
                        resolve_doc_links(parsed, imports, citations, allocations, VERSION, &[])
                            .unwrap();
                    let (fragments, result) =
                        used_by_fragments(parsed, imports, citations, allocations, VERSION)
                            .unwrap();
                    assert_eq!(format!("{result:?}"), format!("{lower:?}"));
                    let (again, repeated) =
                        used_by_fragments(parsed, imports, citations, allocations, VERSION)
                            .unwrap();
                    assert_eq!(fragments, again);
                    assert_eq!(format!("{result:?}"), format!("{repeated:?}"));
                    assert_eq!(
                        before,
                        format!("{parsed:?}{imports:?}{citations:?}{allocations:?}")
                    );
                    let (templates, expanded) =
                        used_by_template_fragments(parsed, imports, citations, allocations, VERSION)
                            .unwrap();
                    assert_eq!(format!("{expanded:?}"), format!("{lower:?}"));
                    let (again, repeated) =
                        used_by_template_fragments(parsed, imports, citations, allocations, VERSION)
                            .unwrap();
                    assert_eq!(templates, again);
                    assert_eq!(format!("{expanded:?}"), format!("{repeated:?}"));
                    assert_eq!(
                        before,
                        format!("{parsed:?}{imports:?}{citations:?}{allocations:?}")
                    );
                    assert_eq!(templates, fragments.iter().map(|fragment| format!(
                        "<section class=\"mizar-used-by\"><h2>Used by</h2>{fragment}</section>\n"
                    )).collect::<Vec<_>>());
                    assert_eq!(fragments.len(), result.used_by.len());
                    for (fragment, used) in fragments.iter().zip(&result.used_by) {
                        assert_eq!(fragment.starts_with(UNAVAILABLE), !used.available);
                        assert_eq!(fragment.matches("<li>").count(), used.citing.len());
                        if used.available && used.citing.is_empty() {
                            assert_eq!(fragment, "<p>Used by: none.</p>\n");
                        } else if !used.available && used.citing.is_empty() {
                            assert_eq!(fragment, UNAVAILABLE);
                        } else {
                            assert!(fragment.ends_with("</ul>\n"));
                        }
                    }
                    result
                }

                #[test]
                fn doc13_used_by_exact_destinations_fallbacks_and_promotion() {
                    let mut app = theorem_publication(
                        "app",
                        [
                            "::: @requires\ntheorem T: thesis by T;",
                            "theorem T: thesis;",
                        ],
                    );
                    let fqn = "app::é%#<&\"'";
                    app.artifacts[0].exports[0].fully_qualified_name = fqn.into();
                    app.summaries[0].exported_labels.push(ExportedLabelSummary {
                        origin_id: "used-by-label".into(),
                        label: "ShortAlias".into(),
                        owner_fully_qualified_name: fqn.into(),
                        visibility: "public".into(),
                        source_range: app.artifacts[0].exports[0].source_range,
                        target_kind: "theorem".into(),
                    });
                    app.summaries[0].refresh_interface_hash().unwrap();
                    app.publish();
                    let (registry, workspace, mut plans, views) = context(&mut [&mut app]);
                    let imports = authenticate_doc_imports(
                        &registry,
                        &workspace,
                        &plans[0],
                        &[],
                        &inputs(&app, &views[0]),
                    )
                    .unwrap();
                    let projections = [
                        citation_projection(
                            &app,
                            0,
                            vec![DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0)))],
                        ),
                        citation_projection(&app, 1, vec![]),
                    ];
                    let citations =
                        authenticate_doc_direct_by(&imports, &[&projections[0], &projections[1]])
                            .unwrap();
                    let mut original = table(&app);
                    original.pages[0].path = "p/é%#&.html".into();
                    original.pages[0].items[0].alias = Some("ShortAlias".into());
                    let allocations = validate(&app, &imports, original.clone()).unwrap();
                    let attached = doc7_attach(&plans[0]);
                    let parsed = parse_comments(&attached, &[]);
                    assert!(!parsed.warnings.is_empty());
                    let lower = checked(&parsed, &imports, &citations, &allocations);
                    assert!(!lower.documentation_failed());
                    let (fragments, _) =
                        used_by_fragments(&parsed, &imports, &citations, &allocations, VERSION)
                            .unwrap();
                    assert_eq!(
                        fragments,
                        [
                            "<ul>\n<li><a href=\"p/%C3%A9%25%23%26.html#app%3A%3A%C3%A9%25%23%3C%26%22%27\">app::é%#&lt;&amp;&quot;&#39;</a></li>\n</ul>\n"
                        ]
                    );
                    let (templates, _) = used_by_template_fragments(
                        &parsed, &imports, &citations, &allocations, VERSION,
                    ).unwrap();
                    assert_eq!(templates, ["<section class=\"mizar-used-by\"><h2>Used by</h2><ul>\n<li><a href=\"p/%C3%A9%25%23%26.html#app%3A%3A%C3%A9%25%23%3C%26%22%27\">app::é%#&lt;&amp;&quot;&#39;</a></li>\n</ul>\n</section>\n"]);
                    for mutation in 0..3 {
                        let mut supplied = original.clone();
                        match mutation {
                            0 => {
                                supplied.pages.remove(0);
                            }
                            1 => supplied.pages[0].items[0].label = None,
                            _ => supplied.pages[0].section_ids.push(fqn.into()),
                        }
                        let allocations = validate(&app, &imports, supplied).unwrap();
                        let result = checked(&parsed, &imports, &citations, &allocations);
                        assert_eq!(result.used_by, lower.used_by);
                        let (fragments, _) =
                            used_by_fragments(&parsed, &imports, &citations, &allocations, VERSION)
                                .unwrap();
                        assert_eq!(
                            fragments,
                            ["<ul>\n<li>app::é%#&lt;&amp;&quot;&#39;</li>\n</ul>\n"]
                        );
                    }
                    let warnings = lower.warnings;
                    drop(parsed);
                    drop(attached);
                    plans[0].profile.fail_on_doc_warnings = true;
                    let promoted = authenticate_doc_imports(
                        &registry,
                        &workspace,
                        &plans[0],
                        &[],
                        &inputs(&app, &views[0]),
                    )
                    .unwrap();
                    let attached = doc7_attach(&plans[0]);
                    let parsed = parse_comments(&attached, &[]);
                    let result = checked(&parsed, &promoted, &citations, &allocations);
                    assert!(result.documentation_failed());
                    assert_eq!(result.warnings, warnings);
                    assert!(!app.root.join("out").exists());
                }

                #[test]
                fn doc13_used_by_binding_refusals_and_unavailable_comments() {
                    let mut app = theorem_publication(
                        "app",
                        [
                            "::: legacy comment\ntheorem T: thesis by T;",
                            "theorem T: thesis;",
                        ],
                    );
                    app.without_comment_projection = true;
                    app.publish();
                    let (registry, workspace, plans, views) = context(&mut [&mut app]);
                    let imports = authenticate_doc_imports(
                        &registry,
                        &workspace,
                        &plans[0],
                        &[],
                        &inputs(&app, &views[0]),
                    )
                    .unwrap();
                    let projections = [
                        citation_projection(
                            &app,
                            0,
                            vec![DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0)))],
                        ),
                        citation_projection(&app, 1, vec![]),
                    ];
                    let citations =
                        authenticate_doc_direct_by(&imports, &[&projections[0], &projections[1]])
                            .unwrap();
                    let allocations = validate(&app, &imports, table(&app)).unwrap();
                    let attached = doc7_attach(&plans[0]);
                    let parsed = parse_comments(&attached, &[]);
                    let result = checked(&parsed, &imports, &citations, &allocations);
                    assert!(result.used_by[0].available);
                    assert_eq!(result.used_by[0].occurrences.len(), 1);
                    assert!(parsed.blocks.is_empty());
                    let mut foreign = theorem_publication(
                        "foreign",
                        ["theorem T: thesis;", "theorem T: thesis;"],
                    );
                    let foreign_imports = authenticated(&mut foreign);
                    let foreign_citations =
                        authenticate_doc_direct_by(&foreign_imports, &[]).unwrap();
                    let foreign_allocations =
                        validate(&foreign, &foreign_imports, table(&foreign)).unwrap();
                    for (inputs, direct_by, allocated, version) in [
                        (&foreign_imports, &citations, &allocations, VERSION),
                        (&imports, &foreign_citations, &allocations, VERSION),
                        (&imports, &citations, &foreign_allocations, VERSION),
                        (&imports, &citations, &allocations, "wrong-version"),
                    ] {
                        assert!(matches!(
                            used_by_fragments(&parsed, inputs, direct_by, allocated, version),
                            Err(DocBuildError::Binding(_))
                        ));
                        assert!(matches!(
                            used_by_template_fragments(&parsed, inputs, direct_by, allocated, version),
                            Err(DocBuildError::Binding(_))
                        ));
                    }
                    for mutation in 0..3 {
                        let mut plan = plans[0].clone();
                        match mutation {
                            0 => plan.request.output_dir.push("foreign-root"),
                            1 => {
                                plan.request.expected_manifest_hash =
                                    mizar_session::hash_text("foreign publication")
                            }
                            _ => plan
                                .index
                                .modules
                                .get_mut(&app.summaries[0].module)
                                .unwrap()
                                .exports[0]
                                .origin_id
                                .push_str("-foreign"),
                        }
                        let attached = doc7_attach(&plan);
                        let parsed = parse_comments(&attached, &[]);
                        assert!(matches!(
                            used_by_fragments(&parsed, &imports, &citations, &allocations, VERSION),
                            Err(DocBuildError::Binding(_))
                        ));
                        assert!(matches!(
                            used_by_template_fragments(&parsed, &imports, &citations, &allocations, VERSION),
                            Err(DocBuildError::Binding(_))
                        ));
                    }
                    let mut attached = doc7_attach(&plans[0]);
                    attached.module = &app.summaries[1].module;
                    let parsed = parse_comments(&attached, &[]);
                    assert!(matches!(
                        used_by_fragments(&parsed, &imports, &citations, &allocations, VERSION),
                        Err(DocBuildError::Binding(_))
                    ));
                    assert!(matches!(
                        used_by_template_fragments(&parsed, &imports, &citations, &allocations, VERSION),
                        Err(DocBuildError::Binding(_))
                    ));
                }
            }

            mod url_output {
                use super::*;
                use mizar_doc::render::url_fragments;

                fn fixture(
                    text: &str,
                    check: impl FnOnce(
                        &Publication,
                        &mut [DocBuildPlan],
                        &AuthenticatedDocImports,
                        &ValidatedDocAllocations,
                    ),
                ) {
                    let mut app = publication(&[("exact.FQN", "Exact")]);
                    document(&mut app, text);
                    let (registry, workspace, mut plans, views) = context(&mut [&mut app]);
                    let imports = authenticate_doc_imports(
                        &registry,
                        &workspace,
                        &plans[0],
                        &[],
                        &inputs(&app, &views[0]),
                    )
                    .unwrap();
                    let allocations = validate(&app, &imports, table(&app)).unwrap();
                    check(&app, &mut plans, &imports, &allocations);
                }

                fn external(parsed: &ParsedComments<'_, '_>) -> Vec<Vec<DocReferenceClassification>> {
                    parsed
                        .blocks
                        .iter()
                        .map(|block| vec![DocReferenceClassification::External; block.destinations.len()])
                        .collect()
                }

                fn output(
                    parsed: &ParsedComments<'_, '_>,
                    imports: &AuthenticatedDocImports,
                    allocations: &ValidatedDocAllocations,
                    classifications: &[Vec<DocReferenceClassification>],
                ) -> Result<(Vec<String>, ResolvedDocLinks), DocBuildError> {
                    let direct_by = authenticate_doc_direct_by(imports, &[]).unwrap();
                    let result = url_fragments(
                        parsed,
                        imports,
                        &direct_by,
                        allocations,
                        VERSION,
                        classifications,
                    );
                    if let Ok((_, links)) = &result {
                        assert!(links.references.iter().all(|reference| reference.encounter_ordinal().is_none()));
                    }
                    result
                }

                fn rejected(result: &ResolvedDocLinks) -> Vec<&DiagnosticDraft> {
                    result
                        .warnings
                        .iter()
                        .filter(|warning| warning.code().to_string() == "W0415")
                        .collect()
                }

                mod flow_output {
                    use super::*;
                    use mizar_doc::{
                        comments::CommentTarget,
                        render::{DocCommentFragments, comment_fragments, comment_template_fragments, opaque_math_fragments},
                    };

                    fn flow(
                        parsed: &ParsedComments<'_, '_>,
                        imports: &AuthenticatedDocImports,
                        allocations: &ValidatedDocAllocations,
                        classes: &[Vec<DocReferenceClassification>],
                    ) -> Result<(DocCommentFragments, ResolvedDocLinks), DocBuildError>
                    {
                        let direct_by = authenticate_doc_direct_by(imports, &[]).unwrap();
                        let before = format!("{parsed:?}{imports:?}{direct_by:?}{allocations:?}{classes:?}");
                        let result = comment_fragments(
                            parsed, CommentTarget::Module, imports, &direct_by, allocations, VERSION, classes,
                        );
                        let expanded = comment_template_fragments(
                            parsed, CommentTarget::Module, imports, &direct_by, allocations, VERSION, classes,
                        );
                        let repeated = comment_template_fragments(
                            parsed, CommentTarget::Module, imports, &direct_by, allocations, VERSION, classes,
                        );
                        assert_eq!(format!("{expanded:?}"), format!("{repeated:?}"));
                        assert_eq!(before, format!("{parsed:?}{imports:?}{direct_by:?}{allocations:?}{classes:?}"));
                        match (&result, expanded) {
                            (Ok((fragments, links)), Ok((templates, resolved))) => {
                                assert_eq!(format!("{links:?}"), format!("{resolved:?}"));
                                assert_eq!(
                                    links.references.iter().map(|reference| (reference.occurrence.block, reference.encounter_ordinal())).collect::<Vec<_>>(),
                                    classes.iter().enumerate().flat_map(|(block, classes)| (0..classes.len()).map(move |ordinal| (block, Some(ordinal)))).collect::<Vec<_>>(),
                                );
                                if let Some(complete) = &fragments.complete {
                                    let [comment, params, see] = templates.unwrap();
                                    assert_eq!(comment.strip_prefix("<div class=\"mizar-comment\">").unwrap().strip_suffix("</div>\n").unwrap(), complete);
                                    let mut rows = params.strip_prefix("<section class=\"mizar-parameters\"><h2>Parameters and returns</h2><table><tbody>").unwrap().strip_suffix("</tbody></table></section>\n").unwrap();
                                    for (_, body) in &fragments.parameters {
                                        rows = rows.strip_prefix("<tr><th scope=\"row\">").unwrap();
                                        rows = rows.split_once("</th><td>").unwrap().1;
                                        rows = rows.strip_prefix(body.as_str()).unwrap().strip_prefix("</td></tr>\n").unwrap();
                                    }
                                    assert!(rows.is_empty());
                                    let mut rows = see.strip_prefix("<section class=\"mizar-see-also\"><h2>See also</h2><ul>").unwrap().strip_suffix("</ul></section>\n").unwrap();
                                    for entry in &fragments.see {
                                        rows = rows.strip_prefix("<li>").unwrap().strip_prefix(entry.as_str()).unwrap().strip_prefix("</li>\n").unwrap();
                                    }
                                    assert!(rows.is_empty());
                                } else {
                                    assert!(templates.is_none());
                                }
                            }
                            (Err(lower), Err(expanded)) => assert_eq!(format!("{lower:?}"), format!("{expanded:?}")),
                            _ => panic!("comment template changed success/refusal"),
                        }
                        result
                    }

                    fn unchanged_links(
                        parsed: &ParsedComments<'_, '_>,
                        imports: &AuthenticatedDocImports,
                        allocations: &ValidatedDocAllocations,
                        links: &ResolvedDocLinks,
                    ) {
                        let occurrences = links.references.iter().map(|reference| reference.occurrence.clone()).collect::<Vec<_>>();
                        let lower = resolve(parsed, imports, allocations, &occurrences);
                        assert_eq!(links.references.len(), lower.references.len());
                        for (reference, lower) in links.references.iter().zip(&lower.references) {
                            assert_eq!(reference.occurrence, lower.occurrence);
                            assert_eq!(reference.outcome, lower.outcome);
                            assert_eq!(reference.candidates, lower.candidates);
                            assert_eq!(reference.routes, lower.routes);
                            assert_eq!(lower.encounter_ordinal(), None);
                        }
                        assert_eq!(links.used_by, lower.used_by);
                        assert_eq!(links.warnings, lower.warnings);
                    }

                    #[test]
                    fn doc13_flow_reference_ordinals_follow_encounters_not_destination_ranges() {
                        use DocReferenceClassification::{External, Label};
                        use DocReferenceForm::{Code, Explicit, See};

                        fixture(
                            "::: [before]: https://before/?a&amp;b\n:::\n::: `Exact` [one][before] ![image][after] [two][before] [nested `ignored`](https://host)\n:::\n::: @param `opaque` $inline$\n:::\n::: @see Exact body\n:::\n::: @see\n:::\n::: $$\n::: `display`\n::: $$\n:::\n::: [after]: https://image\n\n::: `Exact` [again](Exact)\n",
                            |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let classes = [
                                    vec![Label, External, External, External, External, Label],
                                    vec![Label, Label],
                                ];
                                let (_, links) =
                                    flow(&parsed, imports, allocations, &classes).unwrap();
                                let text = &parsed.blocks[0].text;
                                let code = text.find("`Exact`").unwrap();
                                let before = text.find("https://before/?a&amp;b").unwrap();
                                let after = text.find("https://image").unwrap();
                                let nested = text.find("https://host").unwrap();
                                let see = text.find("Exact body").unwrap();
                                for (reference, (form, range, interpreted)) in
                                    links.references[..6].iter().zip([
                                        (Code, code..code + "`Exact`".len(), "Exact"),
                                        (
                                            Explicit,
                                            before..before + "https://before/?a&amp;b".len(),
                                            "https://before/?a&b",
                                        ),
                                        (
                                            Explicit,
                                            after..after + "https://image".len(),
                                            "https://image",
                                        ),
                                        (
                                            Explicit,
                                            before..before + "https://before/?a&amp;b".len(),
                                            "https://before/?a&b",
                                        ),
                                        (
                                            Explicit,
                                            nested..nested + "https://host".len(),
                                            "https://host",
                                        ),
                                        (See, see..see + "Exact".len(), "Exact"),
                                    ])
                                {
                                    assert_eq!(reference.occurrence.form, form);
                                    assert_eq!(reference.occurrence.range, range);
                                    assert_eq!(
                                        reference.occurrence.destination_ranges,
                                        vec![range]
                                    );
                                    assert_eq!(
                                        reference.occurrence.interpreted.as_deref(),
                                        Some(interpreted)
                                    );
                                }
                                assert_eq!(
                                    links.references[1].occurrence.range,
                                    links.references[3].occurrence.range
                                );
                                assert!(
                                    links.references[1].occurrence.range.start
                                        < links.references[0].occurrence.range.start
                                );
                                assert!(
                                    links.references[2].occurrence.range.start
                                        > links.references[5].occurrence.range.start
                                );
                                assert_eq!(links.references[6].encounter_ordinal(), Some(0));
                                unchanged_links(&parsed, imports, allocations, &links);
                                let supplied = links
                                    .references
                                    .iter()
                                    .rev()
                                    .chain(links.references.iter().take(1))
                                    .map(|reference| reference.occurrence.clone())
                                    .collect::<Vec<_>>();
                                let lower = resolve(&parsed, imports, allocations, &supplied);
                                assert_eq!(
                                    lower
                                        .references
                                        .iter()
                                        .map(|reference| &reference.occurrence)
                                        .collect::<Vec<_>>(),
                                    supplied.iter().collect::<Vec<_>>()
                                );
                                assert!(
                                    lower
                                        .references
                                        .iter()
                                        .all(|reference| reference.encounter_ordinal().is_none())
                                );
                            },
                        );
                    }

                    #[test]
                    fn doc13_flow_preserves_complete_content_order_and_raw_recovery() {
                        use mizar_artifact::store::CanonicalJson as J;
                        use mizar_doc::render::summary_text;

                        fixture(
                            "::: # Heading\n:::\n::: > quoted **bold** and *emphasis*\n:::\n::: - first\n::: - second\n:::\n::: @requires required\n:::\n::: @ensures ensured\n:::\n::: @since v1\n:::\n::: @deprecated v2 old\n:::\n::: @unknown opaque\n:::\n::: @param, malformed\n:::\n::: @requires required\n\n::: <script>failed & raw</script>\n::: Second raw line\n\n::: Last neighbor\n",
                            |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let before = format!("{parsed:?}");
                                let (result, links) =
                                    flow(&parsed, imports, allocations, &[vec![], vec![], vec![]])
                                        .unwrap();
                                let html = result.complete.unwrap();
                                let mut cursor = 0;
                                for content in [
                                    "<h1>Heading</h1>",
                                    "<blockquote>",
                                    "<strong>bold</strong>",
                                    "<em>emphasis</em>",
                                    "<ul>",
                                    "<li>first</li>",
                                    "<li>second</li>",
                                    "@requires required",
                                    "@ensures ensured",
                                    "@since v1",
                                    "@deprecated v2 old",
                                    "@unknown opaque",
                                    "@param, malformed",
                                    "@requires required",
                                    "&lt;script&gt;failed &amp; raw&lt;/script&gt;",
                                    "Last neighbor",
                                ] {
                                    cursor += html[cursor..]
                                        .find(content)
                                        .unwrap_or_else(|| panic!("missing {content}: {html}"))
                                        + content.len();
                                }
                                unchanged_links(&parsed, imports, allocations, &links);
                                assert_eq!(format!("{parsed:?}"), before);
                                let mut attached = doc7_attach(&plans[0]);
                                let mut faulty = attached.blocks[1].lines[0].clone();
                                let mizar_artifact::store::CanonicalJson::Array(fields) =
                                    &mut faulty
                                else {
                                    panic!("row")
                                };
                                let mizar_artifact::store::CanonicalJson::String(raw) = &fields[2]
                                else {
                                    panic!("raw")
                                };
                                fields[1] = doc7_range(1, 1 + raw.len());
                                attached.blocks[1].lines[0] = &faulty;
                                let parsed = parse_comments(&attached, &[]);
                                assert!(parsed.blocks[1].fallback);
                                assert!(doc8_codes(&parsed.warnings).contains(&"W0411".into()));
                                let recovery_warnings = parsed.warnings.clone();
                                let before = format!("{parsed:?}");
                                let (result, links) =
                                    flow(&parsed, imports, allocations, &[vec![], vec![], vec![]])
                                        .unwrap();
                                let html = result.complete.unwrap();
                                assert!(
                                    html.find("Heading").unwrap()
                                        < html.find("failed &amp; raw").unwrap()
                                );
                                assert!(
                                    html.find("failed &amp; raw").unwrap()
                                        < html.find("Last neighbor").unwrap()
                                );
                                assert!(!html.contains("<script>"));
                                assert!(html.contains("Second raw line"));
                                unchanged_links(&parsed, imports, allocations, &links);
                                assert_eq!(format!("{parsed:?}"), before);
                                let rows = attached.blocks[1]
                                    .lines
                                    .iter()
                                    .map(|row| (*row).clone())
                                    .collect::<Vec<_>>();
                                for mutation in 0..5 {
                                    let mut rows = rows.clone();
                                    match mutation {
                                        0..=2 => {
                                            let row = usize::from(mutation == 1);
                                            let J::Array(fields) = &mut rows[row] else {
                                                panic!("row")
                                            };
                                            fields[if mutation == 2 { 0 } else { 2 }] =
                                                J::string(if mutation == 2 {
                                                    "single_line"
                                                } else {
                                                    "::: forged\n"
                                                });
                                        }
                                        3 => {
                                            rows.pop();
                                        }
                                        _ => rows.swap(0, 1),
                                    }
                                    let mut attached = doc7_attach(&plans[0]);
                                    attached.blocks[1].lines = rows.iter().collect();
                                    let parsed = parse_comments(&attached, &[]);
                                    assert!(parsed.blocks[1].fallback, "mutation {mutation}");
                                    assert_eq!(parsed.warnings, recovery_warnings);
                                    assert!(
                                        matches!(
                                            summary_text(&parsed, CommentTarget::Module),
                                            Err(DocBuildError::Binding(_))
                                        ),
                                        "mutation {mutation}"
                                    );
                                    assert!(
                                        matches!(
                                            flow(
                                                &parsed,
                                                imports,
                                                allocations,
                                                &[vec![], vec![], vec![]]
                                            ),
                                            Err(DocBuildError::Binding(_))
                                        ),
                                        "mutation {mutation}"
                                    );
                                }
                            },
                        );
                    }

                    #[test]
                    fn doc13_template_exact_wrappers_rows_and_text_escaping() {
                        fixture(
                            "::: @param é&<>\"'{T:slot} body\n:::\n::: @returns\n:::\n::: @see\n",
                            |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                flow(&parsed, imports, allocations, &[vec![]]).unwrap();
                                let direct_by = authenticate_doc_direct_by(imports, &[]).unwrap();
                                let (templates, _) = comment_template_fragments(
                                    &parsed, CommentTarget::Module, imports, &direct_by,
                                    allocations, VERSION, &[vec![]],
                                ).unwrap();
                                let templates = templates.unwrap();
                                assert_eq!(templates[1], "<section class=\"mizar-parameters\"><h2>Parameters and returns</h2><table><tbody><tr><th scope=\"row\">é&amp;&lt;&gt;&quot;&#39;{T:slot}</th><td><p>body</p>\n</td></tr>\n<tr><th scope=\"row\">Returns</th><td></td></tr>\n</tbody></table></section>\n");
                                assert_eq!(templates[2], "<section class=\"mizar-see-also\"><h2>See also</h2><ul><li></li>\n</ul></section>\n");
                            },
                        );
                        fixture("::: λ {F:complete-comment}\n", |_, plans, imports, allocations| {
                            let attached = doc7_attach(&plans[0]);
                            let parsed = parse_comments(&attached, &[]);
                            let direct_by = authenticate_doc_direct_by(imports, &[]).unwrap();
                            let (templates, _) = comment_template_fragments(
                                &parsed, CommentTarget::Module, imports, &direct_by,
                                allocations, VERSION, &[vec![]],
                            ).unwrap();
                            assert_eq!(templates.unwrap()[0], "<div class=\"mizar-comment\"><p>λ {F:complete-comment}</p>\n</div>\n");
                        });
                    }

                    #[test]
                    fn doc13_flow_tag_views_keep_all_occurrences_and_exact_slots() {
                        fixture(
                            "::: @param **raw** first *body*\n::: continuation\n:::\n::: @returns **result**\n:::\n::: @param **raw**\n:::\n::: @param\n:::\n::: @returns\n:::\n::: @see Exact first *see*\n:::\n::: @see Exact first *see*\n:::\n::: @see\n:::\n::: @see [raw](https://slot) *body*\n:::\n::: @param `x y` body\n\n::: @returns last\n",
                            |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let (result, links) = flow(
                                    &parsed,
                                    imports,
                                    allocations,
                                    &[vec![DocReferenceClassification::Label, DocReferenceClassification::Label, DocReferenceClassification::Ordinary], vec![]],
                                )
                                .unwrap();
                                assert_eq!(
                                    result
                                        .parameters
                                        .iter()
                                        .map(|(label, _)| label.as_str())
                                        .collect::<Vec<_>>(),
                                    ["**raw**", "Returns", "**raw**", "", "Returns", "`x", "Returns"]
                                );
                                assert!(
                                    result.parameters[0]
                                        .1
                                        .contains("first <em>body</em>\ncontinuation")
                                );
                                assert!(result.parameters[1].1.contains("<strong>result</strong>"));
                                for index in [2, 3, 4] {
                                    assert!(
                                        result.parameters[index].1.is_empty(),
                                        "{:?}",
                                        result.parameters
                                    );
                                }
                                assert!(result.parameters[5].1.contains("<code>y</code> body"), "{:?}", result.parameters[5]);
                                assert!(result.parameters[6].1.contains("last"));
                                assert_eq!(result.see.len(), 4);
                                assert_eq!(result.see[0], result.see[1]);
                                assert!(
                                    result.see[0].contains(">Exact</a> first <em>see</em>"),
                                    "{:?}",
                                    result.see
                                );
                                assert!(!result.see[0].contains("<p>"));
                                assert!(result.see[2].is_empty());
                                assert_eq!(result.see[3], "[raw](https://slot) <em>body</em>");
                                let html = result.complete.unwrap();
                                assert_eq!(html.matches("@param").count(), 4);
                                assert_eq!(html.matches("@returns").count(), 3);
                                assert_eq!(html.matches("@see").count(), 4);
                                unchanged_links(&parsed, imports, allocations, &links);
                                assert!(
                                    links
                                        .warnings
                                        .iter()
                                        .any(|warning| warning.code().to_string() == "W0405")
                                );
                            },
                        );
                        for text in [
                            "::: > @param `x\n::: > y` body\n",
                            "::: - @param `x\n:::   y` body\n",
                        ] {
                            fixture(text, |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let (result, _) = flow(&parsed, imports, allocations, &[vec![]]).unwrap();
                                assert_eq!(result.parameters[0].0, "`x");
                                assert!(result.parameters[0].1.contains("<code>y</code> body"), "{:?}", result.parameters);
                                assert!(result.complete.unwrap().contains("<code>x y</code> body"));
                            });
                        }
                    }

                    #[test]
                    fn doc13_flow_supplied_reference_outcomes_and_promotion_are_unchanged() {
                        use DocReferenceClassification::{External, Label, Ordinary, Section, Unavailable};
                        let mut app = publication(&[
                            ("exact.FQN", "Exact"),
                            ("one.FQN", "Twin"),
                            ("two.FQN", "Twin"),
                        ]);
                        document(
                            &mut app,
                            "::: `Exact` [missing](Missing) `expression` [ambiguous](Twin) [section](unknown) [external](https://host) [unavailable](Exact)\n:::\n::: @see Exact *body*\n",
                        );
                        let (registry, workspace, mut plans, views) = context(&mut [&mut app]);
                        let imports = authenticate_doc_imports(
                            &registry,
                            &workspace,
                            &plans[0],
                            &[],
                            &inputs(&app, &views[0]),
                        )
                        .unwrap();
                        let allocations = validate(&app, &imports, table(&app)).unwrap();
                        let classes = [vec![Label, Label, Ordinary, Label, Section, External, Unavailable, Label]];
                        let attached = doc7_attach(&plans[0]);
                        let parsed = parse_comments(&attached, &[]);
                        let (result, links) =
                            flow(&parsed, &imports, &allocations, &classes).unwrap();
                        let href = match &links.references[0].outcome {
                            DocLinkOutcome::Linked { href } => href,
                            other => panic!("{other:?}"),
                        };
                        assert_eq!(href, "pages/module-0.html#exact.FQN");
                        let html = result.complete.unwrap();
                        assert!(html.contains(&format!("href=\"{href}\"")), "{html}");
                        assert!(
                            result.see[0]
                                .contains(&format!("href=\"{href}\">Exact</a> <em>body</em>"))
                        );
                        assert_eq!(links.references[1].outcome, DocLinkOutcome::Unresolved);
                        assert_eq!(links.references[2].outcome, DocLinkOutcome::Excluded);
                        assert_eq!(links.references[3].outcome, DocLinkOutcome::Ambiguous);
                        assert_eq!(links.references[4].outcome, DocLinkOutcome::Incomplete);
                        assert_eq!(links.references[5].outcome, DocLinkOutcome::Linked { href: "https://host".into() });
                        assert_eq!(links.references[6].outcome, DocLinkOutcome::Unresolved);
                        assert_eq!(links.references[7].outcome, links.references[0].outcome);
                        assert!(html.contains("<code>expression</code>"));
                        assert!(html.contains("missing"), "{html}");
                        assert!(html.contains("ambiguous"), "{html}");
                        assert!(html.contains("<span class=\"mizar-unavailable\">section (unavailable)</span>"), "{html}");
                        assert!(
                            !html.contains("href=\"Missing\"")
                                && !html.contains("href=\"Twin\"")
                                && !html.contains("href=\"unknown\"")
                        );
                        unchanged_links(&parsed, &imports, &allocations, &links);
                        assert!(!links.documentation_failed());
                        assert!(flow(&parsed, &imports, &allocations, &[]).is_err());
                        let mut extra = classes[0].clone();
                        extra.push(Label);
                        assert!(flow(&parsed, &imports, &allocations, &[extra]).is_err());
                        assert!(
                            flow(&parsed, &imports, &allocations, &[classes[0][..7].to_vec()])
                                .is_err()
                        );
                        drop(parsed);
                        drop(attached);
                        plans[0].profile.fail_on_doc_warnings = true;
                        let imports = authenticate_doc_imports(
                            &registry,
                            &workspace,
                            &plans[0],
                            &[],
                            &inputs(&app, &views[0]),
                        )
                        .unwrap();
                        let attached = doc7_attach(&plans[0]);
                        let parsed = parse_comments(&attached, &[]);
                        let (_, promoted) =
                            flow(&parsed, &imports, &allocations, &classes).unwrap();
                        assert_eq!(promoted.warnings, links.warnings);
                        assert_eq!(promoted.references, links.references);
                        assert!(promoted.documentation_failed());
                    }

                    #[test]
                    fn doc13_flow_url_html_policy_escapes_once_without_label_replay() {
                        fixture(
                            "::: `ordinary`\n:::\n::: @see Exact body\n:::\n::: [reference][r] [safe `code` *unique*](https://host/?a&amp;b) [bad **denied**](javascript:x) ![image](data:x) <i title=\"x\">raw &amp; text</i>\n:::\n::: [r]: https://reference/?a&amp;b\n",
                            |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let classes = [vec![
                                    DocReferenceClassification::Ordinary,
                                    DocReferenceClassification::Label,
                                    DocReferenceClassification::External,
                                    DocReferenceClassification::External,
                                    DocReferenceClassification::External,
                                    DocReferenceClassification::External,
                                ]];
                                let (result, links) =
                                    flow(&parsed, imports, allocations, &classes).unwrap();
                                let html = result.complete.unwrap();
                                assert!(
                                    html.contains(
                                        "<a href=\"https://host/?a&amp;b\">safe <code>code</code> <em>unique</em></a>"
                                    ),
                                    "{html}"
                                );
                                assert!(html.contains("bad <strong>denied</strong>"), "{html}");
                                assert!(
                                    html.contains(
                                        "&lt;i title=&quot;x&quot;&gt;raw &amp; text&lt;/i&gt;"
                                    ),
                                    "{html}"
                                );
                                assert!(html.contains(
                                    "<a href=\"https://reference/?a&amp;b\">reference</a>"
                                ));
                                for label in ["unique", "denied", "image"] {
                                    assert_eq!(html.matches(label).count(), 1, "{html}");
                                }
                                assert!(
                                    !html.contains("<i ")
                                        && !html.contains("href=\"javascript:")
                                        && !html.contains("src=\"data:")
                                        && !html.contains("&amp;amp;")
                                );
                                let (_, lower) =
                                    output(&parsed, imports, allocations, &external(&parsed))
                                        .unwrap();
                                assert_eq!(links.warnings, lower.warnings);
                                assert_eq!(rejected(&links).len(), 2);
                                for (warning, ordinal) in rejected(&links).into_iter().zip([2, 3]) {
                                    let V::List(details) =
                                        &warning.details().entries()["documentation.render.url"]
                                    else {
                                        panic!("URL details")
                                    };
                                    assert_eq!(details[1], V::String(ordinal.to_string()));
                                }
                            },
                        );
                    }

                    #[test]
                    fn doc13_flow_math_preserves_opaque_bytes_and_valid_placement() {
                        fixture(
                            "::: before [$α &amp; x$](https://host) after\n:::\n::: @param x body $β$\n:::\n::: > $$\n::: > γ &amp; <y>\n::: > $$\n:::\n::: @returns $δ$\n",
                            |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let opaque = opaque_math_fragments(&parsed).unwrap();
                                assert_eq!(opaque.len(), 4);
                                let (result, _) =
                                    flow(&parsed, imports, allocations, &external(&parsed))
                                        .unwrap();
                                let html = result.complete.unwrap();
                                let mut cursor = 0;
                                for math in &opaque {
                                    cursor += html[cursor..]
                                        .find(math)
                                        .unwrap_or_else(|| panic!("missing {math}: {html}"))
                                        + math.len();
                                }
                                assert!(html.contains(&format!(
                                    "<a href=\"https://host\">{}</a>",
                                    opaque[0]
                                )));
                                assert!(result.parameters[0].1.contains(&opaque[1]));
                                assert!(result.parameters[1].1.contains(&opaque[3]));
                                let display = html.find(&opaque[2]).unwrap();
                                let preceding = &html[..display];
                                assert!(
                                    preceding.rfind("<p>").is_none_or(|open| preceding
                                        .rfind("</p>")
                                        .is_some_and(|close| close > open)),
                                    "{html}"
                                );
                                assert!(
                                    preceding.rfind("<a ").is_none_or(|open| preceding
                                        .rfind("</a>")
                                        .is_some_and(|close| close > open)),
                                    "{html}"
                                );
                                assert!(opaque[2].contains("data-mizar-block=\"0\" data-mizar-occurrence=\"2\" data-mizar-display=\"true\""));
                                assert!(opaque[2].contains("<span role=\"status\">Mathematics pending</span><code>γ &amp;amp; &lt;y&gt;\n</code></div>\n"));
                            },
                        );
                        for (destination, classification, linked, warnings) in [
                            ("https://host/img", DocReferenceClassification::External, true, 0),
                            ("javascript:x", DocReferenceClassification::External, false, 1),
                            ("https://host/img", DocReferenceClassification::Ordinary, false, 0),
                        ] {
                            fixture(&format!("::: before ![label $ι$]({destination}) after $κ$\n"), |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let opaque = opaque_math_fragments(&parsed).unwrap();
                                assert_eq!(opaque.len(), 2);
                                assert!(parsed.blocks[0].math.iter().all(|math| !math.display));
                                let (result, links) = flow(&parsed, imports, allocations, &[vec![classification]]).unwrap();
                                let html = result.complete.unwrap();
                                if linked {
                                    assert!(html.contains(&format!("<img src=\"https://host/img\" alt=\"label $ι$\">{} after {}", opaque[0], opaque[1])), "{html}");
                                } else {
                                    assert!(html.contains(&format!("label {} after {}", opaque[0], opaque[1])), "{html}");
                                    assert!(!html.contains("<img") && !html.contains("src="));
                                }
                                for fragment in &opaque { assert_eq!(html.matches(fragment).count(), 1, "{html}"); }
                                assert_eq!(rejected(&links).len(), warnings);
                            });
                        }
                        for source in [
                            "::: - *before\n:::   $$x$$\n:::   after*\n",
                            "::: - [**before\n:::   $$x$$\n:::   after**](https://host)\n",
                        ] {
                            fixture(source, |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                assert_eq!(parsed.blocks[0].math.len(), 1);
                                assert!(parsed.blocks[0].math[0].display);
                                let opaque = opaque_math_fragments(&parsed).unwrap();
                                let (result, _) = flow(&parsed, imports, allocations, &external(&parsed)).unwrap();
                                let html = result.complete.unwrap();
                                let display = html.find(&opaque[0]).unwrap();
                                let preceding = &html[..display];
                                for tag in ["p", "a", "em", "strong"] {
                                    assert!(preceding.rfind(&format!("<{tag}")).is_none_or(|open| preceding.rfind(&format!("</{tag}>")).is_some_and(|close| close > open)), "{tag}: {html}");
                                }
                                assert_eq!(html.matches(&opaque[0]).count(), 1);
                                assert!(html.contains("<li>") && html.contains("before") && html.contains("after"));
                            });
                        }
                    }

                    #[test]
                    fn doc13_flow_absence_empty_and_tampered_bindings_remain_distinct() {
                        for (text, expected) in [("::: available\n", None), ("::: \n", Some(""))] {
                            fixture(text, |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let classes = vec![vec![]; parsed.blocks.len()];
                                let target = if expected.is_none() { CommentTarget::Item(&attached.input.exports[0]) } else { CommentTarget::Module };
                                let direct_by = authenticate_doc_direct_by(imports, &[]).unwrap();
                                let (result, _) = comment_fragments(&parsed, target, imports, &direct_by, allocations, VERSION, &classes).unwrap();
                                assert_eq!(result.complete.as_deref(), expected);
                                let (templates, _) = comment_template_fragments(&parsed, target, imports, &direct_by, allocations, VERSION, &classes).unwrap();
                                assert_eq!(templates, expected.map(|_| [
                                    "<div class=\"mizar-comment\"></div>\n".into(),
                                    "<section class=\"mizar-parameters\"><h2>Parameters and returns</h2><table><tbody></tbody></table></section>\n".into(),
                                    "<section class=\"mizar-see-also\"><h2>See also</h2><ul></ul></section>\n".into(),
                                ]));
                            });
                        }
                        fixture(
                            "::: @param x $math$ [link](https://host)\n",
                            |_, plans, imports, allocations| {
                                let attached = doc7_attach(&plans[0]);
                                let parsed = parse_comments(&attached, &[]);
                                let before = format!("{parsed:?}");
                                let plan_before = plans[0].clone();
                                let direct_by = authenticate_doc_direct_by(imports, &[]).unwrap();
                                let foreign = attached.input.exports[0].clone();
                                assert!(
                                    comment_fragments(
                                        &parsed,
                                        CommentTarget::Item(&foreign),
                                        imports,
                                        &direct_by,
                                        allocations,
                                        VERSION,
                                        &external(&parsed)
                                    )
                                    .is_err()
                                );
                                assert!(
                                    comment_fragments(
                                        &parsed,
                                        CommentTarget::Module,
                                        imports,
                                        &direct_by,
                                        allocations,
                                        "wrong",
                                        &external(&parsed)
                                    )
                                    .is_err()
                                );
                                assert!(
                                    comment_template_fragments(
                                        &parsed,
                                        CommentTarget::Item(&foreign),
                                        imports,
                                        &direct_by,
                                        allocations,
                                        VERSION,
                                        &external(&parsed)
                                    )
                                    .is_err()
                                );
                                assert!(
                                    comment_template_fragments(
                                        &parsed,
                                        CommentTarget::Module,
                                        imports,
                                        &direct_by,
                                        allocations,
                                        "wrong",
                                        &external(&parsed)
                                    )
                                    .is_err()
                                );
                                let mut other = publication(&[("foreign.FQN", "Other")]);
                                let foreign_imports = authenticated(&mut other);
                                assert!(
                                    flow(
                                        &parsed,
                                        &foreign_imports,
                                        allocations,
                                        &external(&parsed)
                                    )
                                    .is_err()
                                );
                                for change in 0..6 {
                                    let mut tampered = parse_comments(&attached, &[]);
                                    match change {
                                        0 => tampered.blocks[0].text.push('!'),
                                        1 => tampered.blocks[0].fields[0].slot = Some(0..1),
                                        2 => tampered.blocks[0].math[0].content.clear(),
                                        3 => tampered.blocks[0].events.clear(),
                                        4 => tampered.blocks[0].destinations[0].1 = 0..1,
                                        _ => tampered.blocks[0].source_map.clear(),
                                    }
                                    let before = format!("{tampered:?}");
                                    assert!(
                                        flow(&tampered, imports, allocations, &external(&parsed))
                                            .is_err(),
                                        "change {change}"
                                    );
                                    assert_eq!(format!("{tampered:?}"), before);
                                }
                                assert_eq!(format!("{parsed:?}"), before);
                                assert_eq!(plans[0], plan_before);
                                let lower =
                                    output(&parsed, imports, allocations, &external(&parsed))
                                        .unwrap();
                                unchanged_links(&parsed, imports, allocations, &lower.1);
                                let mut unavailable = plans[0].clone();
                                unavailable
                                    .index
                                    .modules
                                    .get_mut(attached.module)
                                    .unwrap()
                                    .comment_projection =
                                    mizar_artifact::store::CanonicalJson::Null;
                                let unavailable = doc7_attach(&unavailable);
                                let unavailable = parse_comments(&unavailable, &[]);
                                assert!(!unavailable.available());
                                assert!(flow(&unavailable, imports, allocations, &[]).is_err());
                                assert!(output(&unavailable, imports, allocations, &[]).is_err());
                            },
                        );
                    }
                }

                #[test]
                fn doc13_url_predicate_exact_values_and_escaped_html() {
                    let accepted = [
                        "HTTPS://host",
                        "mailto:a@b",
                        "../a",
                        "#x",
                        "//host/a",
                        "",
                        "javascript%3Aalert(1)",
                        "a/b:c",
                        "a?b:c",
                        "a#b:c",
                        " HTTPS://host ",
                        "a&amp;b",
                        "https://host/&quot;x",
                        "a\u{85}b",
                        "a\u{9f}b",
                    ];
                    let denied = [
                        "javascript:alert(1)",
                        "data:x",
                        "1http:x",
                        ":x",
                        " javaScript:x ",
                        "a\\b",
                        "a&#92;b",
                        "a&#9;b",
                        "a&#10;b",
                        "a&#13;b",
                        "a\u{1}b",
                        "a\u{7f}b",
                        "jav&#x61;script:x",
                    ];
                    let text = accepted
                        .iter()
                        .chain(&denied)
                        .enumerate()
                        .map(|(i, destination)| format!("::: [label{i}](<{destination}>)\n"))
                        .chain(std::iter::once("::: <img src=x>\n".into()))
                        .collect::<String>();
                    fixture(&text, |_, plans, imports, allocations| {
                        let attached = doc7_attach(&plans[0]);
                        let parsed = parse_comments(&attached, &[]);
                        assert_eq!(
                            parsed.blocks[0].destinations.len(),
                            accepted.len() + denied.len()
                        );
                        let (fragments, result) =
                            output(&parsed, imports, allocations, &external(&parsed)).unwrap();
                        let warnings = rejected(&result);
                        assert_eq!(warnings.len(), denied.len());
                        for (ordinal, (warning, raw)) in warnings.iter().zip(denied).enumerate() {
                            let V::List(details) = &warning.details().entries()["documentation.render.url"]
                            else {
                                panic!("url detail")
                            };
                            assert_eq!(details[0], V::String("link".into()));
                            assert_eq!(
                                details[1],
                                V::String((accepted.len() + ordinal).to_string())
                            );
                            assert_eq!(details[2], V::String(raw.into()));
                        }
                        let html = fragments.concat();
                        for href in [
                            "HTTPS://host",
                            "javascript%3Aalert(1)",
                            "a/b:c",
                            "a?b:c",
                            "a#b:c",
                            " HTTPS://host ",
                            "a&amp;b",
                            "https://host/&quot;x",
                            "a\u{85}b",
                            "a\u{9f}b",
                        ] {
                            assert!(html.contains(&format!("href=\"{href}\"")), "{html}");
                        }
                        assert!(html.contains("&lt;img src=x&gt;"), "{html}");
                        assert!(!html.contains("<img src=x>"));
                        for ordinal in accepted.len()..accepted.len() + denied.len() {
                            assert!(html.contains(&format!("label{ordinal}")));
                        }
                    });
                }

                #[test]
                fn doc13_url_genuine_destinations_spelling_ordinals_and_full_subjects() {
                    fixture(
                        "::: [inline](jav&#x61;script:x) ![image](data:x) <https://host> <a@b.test> [empty]() [ref][r] [again][r]\n::: ` [code](data:x) `\n:::\n::: $$\n::: [math](data:x)\n::: $$\n:::\n::: [r]: javascript:ref\n",
                        |app, plans, imports, allocations| {
                            let attached = doc7_attach(&plans[0]);
                            let parsed = parse_comments(&attached, &[]);
                            let block = &parsed.blocks[0];
                            let raw = block
                                .destinations
                                .iter()
                                .map(|(_, range)| &block.text[range.clone()])
                                .collect::<Vec<_>>();
                            assert_eq!(
                                raw,
                                [
                                    "jav&#x61;script:x",
                                    "data:x",
                                    "https://host",
                                    "a@b.test",
                                    "",
                                    "javascript:ref",
                                    "javascript:ref"
                                ]
                            );
                            assert_eq!(block.destinations[5].1, block.destinations[6].1);
                            assert_eq!(
                                block.interpreted_destination(3).as_deref(),
                                Some("mailto:a@b.test")
                            );
                            assert!(
                                block
                                    .destinations
                                    .windows(2)
                                    .all(|pair| pair[0].0 < pair[1].0)
                            );
                            let (fragments, result) =
                                output(&parsed, imports, allocations, &external(&parsed)).unwrap();
                            assert!(fragments.concat().contains("href=\"mailto:a@b.test\""));
                            assert_eq!(result.references.len(), 7);
                            assert_eq!(
                                result.references[0].occurrence.interpreted.as_deref(),
                                Some("javascript:x")
                            );
                            assert_eq!(
                                result.references[3].occurrence.interpreted.as_deref(),
                                Some("mailto:a@b.test")
                            );
                            let warnings = rejected(&result);
                            assert_eq!(warnings.len(), 4);
                            for (warning, (ordinal, kind, interpreted)) in warnings.iter().zip([
                                (0, "link", "javascript:x"),
                                (1, "image", "data:x"),
                                (5, "link", "javascript:ref"),
                                (6, "link", "javascript:ref"),
                            ]) {
                                assert_eq!(
                                    warning.details().entries()["documentation.render.url"],
                                    V::List(vec![
                                        V::String(kind.into()),
                                        V::String(ordinal.to_string()),
                                        V::String(raw[ordinal].into()),
                                        V::String(interpreted.into())
                                    ])
                                );
                                let V::List(subject) =
                                    &warning.details().entries()["documentation.occurrence"]
                                else {
                                    panic!("occurrence")
                                };
                                assert_eq!(subject[0], V::String(app.hash.to_lower_hex()));
                                let module = &app.summaries[0].module;
                                assert_eq!(
                                    subject[1],
                                    V::List(vec![
                                        V::String(module.package_id.clone()),
                                        V::List(
                                            module
                                                .package_version
                                                .iter()
                                                .cloned()
                                                .map(V::String)
                                                .collect()
                                        ),
                                        V::List(
                                            module
                                                .lockfile_identity
                                                .iter()
                                                .cloned()
                                                .map(V::String)
                                                .collect()
                                        ),
                                        V::String(module.module_path.clone()),
                                        V::String(module.language_edition.clone())
                                    ])
                                );
                                assert_eq!(subject[2], V::List(vec![V::String("module".into())]));
                                assert_eq!(subject[3], V::String("0".into()));
                                assert_eq!(
                                    subject[4],
                                    V::String("documentation.render.rejected_url".into())
                                );
                                let range = &block.destinations[ordinal].1;
                                assert_eq!(
                                    subject[5],
                                    V::List(vec![
                                        V::String(range.start.to_string()),
                                        V::String(range.end.to_string())
                                    ])
                                );
                            }
                        },
                    );
                }

                #[test]
                fn doc13_url_control_whitespace_preserves_destination_and_location() {
                    fixture(
                        "::: [vt](\u{b}javascript:x) [ff](\u{c}javascript:x) [ref-vt][vt] [ref-ff][ff]\n:::\n::: [vt]:\u{b}javascript:x\n::: [ff]:\u{c}javascript:x\n",
                        |app, plans, imports, allocations| {
                            let source = &app.frontend[0].source;
                            let loaded = mizar_session::LoadedSource {
                                source_id: source.source_id,
                                package_id: source.package_id.clone(),
                                module_path: source.module_path.clone(),
                                normalized_path: source.normalized_path.clone(),
                                text: source.source_text.clone(),
                                source_hash: source.source_hash,
                                edition: source.edition.clone(),
                                origin: source.origin.clone(),
                                line_map: source.line_map.clone(),
                                loading_map: source.loading_map.clone(),
                                generated_anchor: source.generated_anchor.clone(),
                            };
                            let attached =
                                attach_comments(&plans[0], &app.summaries[0].module, Some(&loaded))
                                    .unwrap();
                            let parsed = parse_comments(&attached, &[]);
                            let block = &parsed.blocks[0];
                            let raw = "javascript:x";
                            let logical = block.text.match_indices(raw).map(|(i, _)| i).collect::<Vec<_>>();
                            let mapped = loaded.text.match_indices(raw).map(|(i, _)| i).collect::<Vec<_>>();
                            assert_eq!(block.destinations.len(), 4);
                            let (fragments, result) =
                                output(&parsed, imports, allocations, &external(&parsed)).unwrap();
                            assert_eq!(fragments, ["vt", "ff", "ref-vt", "ref-ff"]);
                            let warnings = rejected(&result);
                            assert_eq!(warnings.len(), 4);
                            for (ordinal, warning) in warnings.iter().enumerate() {
                                let range = logical[ordinal]..logical[ordinal] + raw.len();
                                assert_eq!(block.destinations[ordinal].1, range);
                                assert_eq!(&block.text[range.clone()], raw);
                                assert_eq!(block.interpreted_destination(ordinal).as_deref(), Some(raw));
                                assert_eq!(
                                    warning.details().entries()["documentation.render.url"],
                                    V::List(vec![
                                        V::String("link".into()),
                                        V::String(ordinal.to_string()),
                                        V::String(raw.into()),
                                        V::String(raw.into()),
                                    ])
                                );
                                let V::List(subject) =
                                    &warning.details().entries()["documentation.occurrence"]
                                else {
                                    panic!("occurrence")
                                };
                                assert_eq!(
                                    subject[5],
                                    V::List(vec![
                                        V::String(range.start.to_string()),
                                        V::String(range.end.to_string()),
                                    ])
                                );
                                let expected = mizar_session::SourceRange {
                                    source_id: loaded.source_id,
                                    start: mapped[ordinal],
                                    end: mapped[ordinal] + raw.len(),
                                };
                                assert!(matches!(warning.primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range() == expected));
                                assert!(warning.secondary_spans().is_empty());
                            }
                        },
                    );
                }

                #[test]
                fn doc13_url_label_html_emits_once_with_adjacent_html_retained() {
                    fixture(
                        "::: [before *<b>R &amp; `code`</b>* after](javascript:x) [before *<i>A &amp; `code`</i>* after](https://host) ![before *<u>R &amp; `code`</u>* after](data:x) ![before *<em>A &amp; `code`</em>* after](https://image) <hr>\n",
                        |_, plans, imports, allocations| {
                            let attached = doc7_attach(&plans[0]);
                            let parsed = parse_comments(&attached, &[]);
                            assert_eq!(parsed.blocks[0].destinations.len(), 4);
                            let (fragments, result) =
                                output(&parsed, imports, allocations, &external(&parsed)).unwrap();
                            assert_eq!(
                                fragments,
                                [
                                    "before &lt;b&gt;R &amp; code&lt;/b&gt; after",
                                    "<a href=\"https://host\">before &lt;i&gt;A &amp; code&lt;/i&gt; after</a>",
                                    "before &lt;u&gt;R &amp; code&lt;/u&gt; after",
                                    "<img src=\"https://image\" alt=\"before &lt;em&gt;A &amp; code&lt;/em&gt; after\">",
                                    "&lt;hr&gt;",
                                ]
                            );
                            assert_eq!(rejected(&result).len(), 2);
                        },
                    );
                }

                #[test]
                fn doc13_url_forged_math_cannot_suppress_html() {
                    fixture(
                        "::: [label](https://host) <hr>\n",
                        |_, plans, imports, allocations| {
                            let attached = doc7_attach(&plans[0]);
                            let mut parsed = parse_comments(&attached, &[]);
                            let (fragments, _) =
                                output(&parsed, imports, allocations, &external(&parsed)).unwrap();
                            assert_eq!(fragments, ["<a href=\"https://host\">label</a>", "&lt;hr&gt;"]);
                            let start = parsed.blocks[0].text.find("<hr>").unwrap();
                            parsed.blocks[0].math.push(mizar_doc::markdown::MathRange {
                                range: start..start + 4,
                                content: std::iter::once(start + 1..start + 3).collect(),
                                display: true,
                            });
                            assert!(matches!(
                                output(&parsed, imports, allocations, &external(&parsed)),
                                Err(DocBuildError::Binding(_))
                            ));
                        },
                    );
                }

                #[test]
                fn doc13_url_rejects_altered_math_metadata() {
                    fixture(
                        "::: $x$\n:::\n::: $$\n::: y <z>\n::: $$\n",
                        |_, plans, imports, allocations| {
                            let attached = doc7_attach(&plans[0]);
                            for change in 0..5 {
                                let mut parsed = parse_comments(&attached, &[]);
                                assert_eq!(parsed.blocks[0].math.len(), 2);
                                let math = &mut parsed.blocks[0].math;
                                match change {
                                    0 => math[0].range.end -= 1,
                                    1 => math[0].content[0].end -= 1,
                                    2 => math[0].display = !math[0].display,
                                    3 => {
                                        math.remove(0);
                                    }
                                    _ => math.swap(0, 1),
                                }
                                assert!(
                                    matches!(
                                        output(&parsed, imports, allocations, &external(&parsed)),
                                        Err(DocBuildError::Binding(_))
                                    ),
                                    "math metadata change {change}"
                                );
                            }
                        },
                    );
                }

                #[test]
                fn doc13_url_mapped_segments_never_bridge_and_unmapped_keeps_block() {
                    fixture(
                        "::: [visible](javascript:bad) $x$ <hr>\n:::\n::: $$\n::: y <z>\n::: $$\n",
                        |app, plans, imports, allocations| {
                            let source = &app.frontend[0].source;
                            let loaded = mizar_session::LoadedSource {
                                source_id: source.source_id,
                                package_id: source.package_id.clone(),
                                module_path: source.module_path.clone(),
                                normalized_path: source.normalized_path.clone(),
                                text: source.source_text.clone(),
                                source_hash: source.source_hash,
                                edition: source.edition.clone(),
                                origin: source.origin.clone(),
                                line_map: source.line_map.clone(),
                                loading_map: source.loading_map.clone(),
                                generated_anchor: source.generated_anchor.clone(),
                            };
                            let attached =
                                attach_comments(&plans[0], &app.summaries[0].module, Some(&loaded))
                                    .unwrap();
                            let mut parsed = parse_comments(&attached, &[]);
                            let math = mizar_doc::render::opaque_math_fragments(&parsed).unwrap();
                            assert_eq!(math.len(), 2);
                            assert!(!parsed.blocks[0].math[0].display);
                            assert!(parsed.blocks[0].math[1].display);
                            let checked_output = |parsed: &ParsedComments<'_, '_>| {
                                assert_eq!(
                                    mizar_doc::render::opaque_math_fragments(parsed).unwrap(),
                                    math
                                );
                                let (fragments, result) =
                                    output(parsed, imports, allocations, &external(parsed)).unwrap();
                                assert_eq!(fragments, ["visible", "&lt;hr&gt;"]);
                                result
                            };
                            let (_, range) = parsed.blocks[0].destinations[0].clone();
                            let start = loaded.text.find("javascript:bad").unwrap();
                            let expected = |a, b| mizar_session::SourceRange {
                                source_id: loaded.source_id,
                                start: start + a,
                                end: start + b,
                            };
                            let result = checked_output(&parsed);
                            assert!(
                                matches!(rejected(&result)[0].primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range() == expected(0, range.len()))
                            );
                            let map = parsed.blocks[0].source_map.clone();
                            let mapped_start = map
                                .iter()
                                .find(|(logical, _)| {
                                    logical.start <= range.start && range.end <= logical.end
                                })
                                .map(|(logical, mapped)| mapped.start + range.start - logical.start)
                                .unwrap();
                            parsed.blocks[0].source_map = vec![(
                                range.clone(),
                                mizar_session::TextRange::new(
                                    mapped_start + 1,
                                    mapped_start + range.len() + 1,
                                ),
                            )];
                            assert!(matches!(
                                output(&parsed, imports, allocations, &external(&parsed)),
                                Err(DocBuildError::Binding(_))
                            ));
                            parsed.blocks[0].source_map = vec![
                                (
                                    range.start..range.start + 4,
                                    mizar_session::TextRange::new(mapped_start, mapped_start + 4),
                                ),
                                (
                                    range.start + 6..range.end,
                                    mizar_session::TextRange::new(
                                        mapped_start + 6,
                                        mapped_start + range.len(),
                                    ),
                                ),
                            ];
                            let result = checked_output(&parsed);
                            let warning = rejected(&result)[0];
                            assert!(
                                matches!(warning.primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range() == expected(0, 4))
                            );
                            assert_eq!(
                                warning
                                    .secondary_spans()
                                    .iter()
                                    .map(|span| span.range())
                                    .collect::<Vec<_>>(),
                                [expected(6, range.len())]
                            );
                            parsed.blocks[0].source_map.truncate(1);
                            let partial = checked_output(&parsed);
                            assert!(
                                matches!(rejected(&partial)[0].primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range() == expected(0, 4))
                            );
                            parsed.blocks[0].source_map.clear();
                            let unmapped = checked_output(&parsed);
                            assert!(matches!(
                                rejected(&unmapped)[0].primary_location(),
                                DiagnosticPrimaryLocation::Documentation {
                                    block_ordinal: 0,
                                    ..
                                }
                            ));
                            assert!(rejected(&unmapped)[0].secondary_spans().is_empty());
                        },
                    );
                }

                #[test]
                fn doc13_url_classification_remains_authoritative_for_shared_references() {
                    fixture(
                        "::: [label](Exact) [fqn](exact.FQN) [section](sec) [ordinary](javascript:x) [unknown](data:x) [first][r] [second][r]\n:::\n::: [r]: javascript:shared\n",
                        |_, plans, imports, allocations| {
                            let attached = doc7_attach(&plans[0]);
                            let parsed = parse_comments(&attached, &[]);
                            let classes = vec![vec![
                                DocReferenceClassification::Label,
                                DocReferenceClassification::Fqn,
                                DocReferenceClassification::Section,
                                DocReferenceClassification::Ordinary,
                                DocReferenceClassification::Unavailable,
                                DocReferenceClassification::External,
                                DocReferenceClassification::Ordinary,
                            ]];
                            let (fragments, result) =
                                output(&parsed, imports, allocations, &classes).unwrap();
                            assert!(matches!(
                                result.references[0].outcome,
                                DocLinkOutcome::Linked { .. }
                            ));
                            assert!(matches!(
                                result.references[1].outcome,
                                DocLinkOutcome::Linked { .. }
                            ));
                            assert!(matches!(
                                result.references[2].outcome,
                                DocLinkOutcome::Incomplete | DocLinkOutcome::Unresolved
                            ));
                            assert_eq!(result.references[3].outcome, DocLinkOutcome::Excluded);
                            assert_eq!(result.references[4].outcome, DocLinkOutcome::Unresolved);
                            assert_eq!(result.references[6].outcome, DocLinkOutcome::Excluded);
                            let warnings = rejected(&result);
                            assert_eq!(warnings.len(), 1);
                            let V::List(url) = &warnings[0].details().entries()["documentation.render.url"]
                            else {
                                panic!("url")
                            };
                            assert_eq!(url[1], V::String("5".into()));
                            assert_eq!(reference_warnings(&result).len(), 2);
                            assert!(!fragments.concat().contains("href=\"javascript:"));
                        },
                    );
                }

                #[test]
                fn doc13_url_failed_views_shape_and_lower_binding_refuse_locally() {
                    fixture(
                        "::: [failed](data:x)\n\n::: [neighbor](javascript:x)\n",
                        |_, plans, imports, allocations| {
                            let attached = doc7_attach(&plans[0]);
                            let parsed = parse_comments(&attached, &[]);
                            assert_eq!(parsed.blocks.len(), 2);
                            let direct_by = authenticate_doc_direct_by(imports, &[]).unwrap();
                            assert!(matches!(
                                url_fragments(
                                    &parsed,
                                    imports,
                                    &direct_by,
                                    allocations,
                                    "wrong-version",
                                    &external(&parsed)
                                ),
                                Err(DocBuildError::Binding(_))
                            ));
                            let mut tampered = parse_comments(&attached, &[]);
                            let label = tampered.blocks[0].text.find("failed").unwrap();
                            tampered.blocks[0].destinations[0].1 = label..label + "failed".len();
                            assert!(matches!(
                                output(&tampered, imports, allocations, &external(&tampered)),
                                Err(DocBuildError::Binding(_))
                            ));
                            let mut tampered = parse_comments(&attached, &[]);
                            let first_event = tampered.blocks[0].destinations[0].0;
                            let neighbor_event = parsed.blocks[1].destinations[0].0;
                            tampered.blocks[0].events[first_event].0 =
                                parsed.blocks[1].events[neighbor_event].0.clone();
                            assert!(matches!(
                                output(&tampered, imports, allocations, &external(&tampered)),
                                Err(DocBuildError::Binding(_))
                            ));
                            assert!(output(&parsed, imports, allocations, &[]).is_err());
                            let mut classes = external(&parsed);
                            classes[0].clear();
                            assert!(output(&parsed, imports, allocations, &classes).is_err());
                            let invalid = mizar_artifact::store::CanonicalJson::Null;
                            let mut failed = doc7_attach(&plans[0]);
                            failed.blocks[0].lines[0] = &invalid;
                            let failed = parse_comments(&failed, &[]);
                            assert!(failed.blocks[0].fallback);
                            assert!(!failed.warnings.is_empty());
                            let (_, result) = output(&failed, imports, allocations, &classes).unwrap();
                            assert!(result.warnings.starts_with(&failed.warnings));
                            assert_eq!(rejected(&result).len(), 1);
                            assert!(matches!(
                                rejected(&result)[0].primary_location(),
                                DiagnosticPrimaryLocation::Documentation {
                                    block_ordinal: 1,
                                    ..
                                }
                            ));
                            let mut changed = plans[0].clone();
                            changed
                                .index
                                .modules
                                .values_mut()
                                .next()
                                .unwrap()
                                .comment_projection = mizar_artifact::store::CanonicalJson::Null;
                            let unavailable = doc7_attach(&changed);
                            let unavailable = parse_comments(&unavailable, &[]);
                            assert!(!unavailable.available());
                            assert!(output(&unavailable, imports, allocations, &[]).is_err());
                        },
                    );
                    fixture(
                        ":: ordinary ::: marker\n",
                        |_, plans, imports, allocations| {
                            let attached = doc7_attach(&plans[0]);
                            let parsed = parse_comments(&attached, &[]);
                            assert!(parsed.available());
                            assert!(parsed.blocks.is_empty());
                            assert!(
                                output(&parsed, imports, allocations, &[])
                                    .unwrap()
                                    .0
                                    .is_empty()
                            );
                        },
                    );
                }

                #[test]
                fn doc13_url_safe_output_sink_cli_profile_and_input_preservation() {
                    use mizar_diagnostics::{
                        aggregator::BuildDiagnosticIndex,
                        failure_record::PipelinePhase,
                        render::{
                            DiagnosticRenderInput, DiagnosticSourceContext, RenderOptions,
                            render_diagnostics,
                        },
                        sink::{DiagnosticProducerScope, DiagnosticSink},
                    };
                    struct Portable;
                    impl DiagnosticSourceContext for Portable {
                        fn path_for(&self, _: mizar_session::SourceId) -> Option<&str> {
                            None
                        }
                        fn source_key_for(&self, _: mizar_session::SourceId) -> String {
                            "portable".into()
                        }
                        fn line_text(&self, _: mizar_session::SourceId, _: u32) -> Option<&str> {
                            None
                        }
                        fn line_column(
                            &self,
                            _: mizar_session::SourceRange,
                        ) -> Option<mizar_session::LineColumnRange> {
                            None
                        }
                    }
                    let mut app = publication(&[("m.é%#", "Exact")]);
                    document(
                        &mut app,
                        "::: [text `code` <i>html</i>](javascript:x) ![alternative](data:x) [safe](https://host/?a&amp;b) ![alt <i>& \"quoted\"](https://host/img?a&amp;b&quot;x)\n",
                    );
                    let (registry, workspace, mut plans, views) = context(&mut [&mut app]);
                    let saved = plans[0].clone();
                    let paths = std::iter::once("artifact-manifest.json".to_owned())
                        .chain(
                            app.manifest
                                .modules
                                .iter()
                                .flat_map(|entry| {
                                    [
                                        Some(entry.artifact_file.clone()),
                                        entry.module_summary_file.clone(),
                                        Some(entry.source_file.clone()),
                                    ]
                                })
                                .flatten(),
                        )
                        .chain(app.manifest.modules.iter().flat_map(|entry| {
                            entry
                                .proof_witnesses
                                .iter()
                                .map(|witness| witness.witness_path.clone())
                        }))
                        .collect::<Vec<_>>();
                    let bytes = paths
                        .iter()
                        .map(|path| std::fs::read(app.root.join(path)).unwrap())
                        .collect::<Vec<_>>();
                    let imports = authenticate_doc_imports(
                        &registry,
                        &workspace,
                        &plans[0],
                        &[],
                        &inputs(&app, &views[0]),
                    )
                    .unwrap();
                    let allocations = validate(&app, &imports, table(&app)).unwrap();
                    let attached = doc7_attach(&plans[0]);
                    let parsed = parse_comments(&attached, &[]);
                    let (fragments, result) =
                        output(&parsed, &imports, &allocations, &external(&parsed)).unwrap();
                    let html = fragments.concat();
                    assert!(html.contains("text code &lt;i&gt;html&lt;/i&gt;"), "{html}");
                    assert!(html.contains("alternative"));
                    assert!(html.contains("href=\"https://host/?a&amp;b\""));
                    assert!(html.contains("<img src=\"https://host/img?a&amp;b&quot;x\" alt=\"alt &lt;i&gt;&amp; &quot;quoted&quot;\">"), "{html}");
                    assert!(!html.contains("href=\"javascript:") && !html.contains("src=\"data:"));
                    assert!(!result.documentation_failed());
                    let drafts = result.warnings.clone();
                    let snapshot = plans[0].snapshot;
                    let batch = |drafts: Vec<DiagnosticDraft>| {
                        let mut sink = DiagnosticSink::new(DiagnosticProducerScope::new(
                            PipelinePhase::Documentation,
                            snapshot,
                            "url-output",
                        ));
                        for draft in drafts {
                            sink.emit(draft).unwrap();
                        }
                        sink.into_batch()
                    };
                    let index = BuildDiagnosticIndex::from_batches(
                        snapshot,
                        vec![batch(drafts.iter().chain(&drafts).cloned().collect())],
                    )
                    .unwrap();
                    let replay = BuildDiagnosticIndex::from_batches(
                        snapshot,
                        vec![batch(drafts.iter().rev().cloned().collect())],
                    )
                    .unwrap();
                    assert_eq!(index.records(), replay.records());
                    assert_eq!(index.len(), drafts.len());
                    let cli = render_diagnostics(DiagnosticRenderInput::new(
                        index.records(),
                        &Portable,
                        RenderOptions::plain(),
                    ));
                    assert_eq!(cli.matches("warning[W0415]").count(), 2);
                    assert!(cli.contains("Documentation URL is rejected by output policy"));
                    assert!(cli.contains("documentation.render.rejected_url"));
                    assert!(cli.contains(&format!("publication={}", app.hash.to_lower_hex())));
                    for draft in &drafts {
                        assert!(
                            index
                                .records()
                                .iter()
                                .any(|record| record.code() == draft.code()
                                    && record.details() == draft.details())
                        );
                    }
                    let stale = BuildDiagnosticIndex::from_batches(
                        snapshot_id(255_255),
                        vec![batch(drafts.clone())],
                    )
                    .unwrap();
                    assert!(stale.is_empty());
                    assert_eq!(stale.obsolete_drafts().len(), drafts.len());
                    drop(parsed);
                    drop(attached);
                    plans[0].profile.fail_on_doc_warnings = true;
                    let promoted = authenticate_doc_imports(
                        &registry,
                        &workspace,
                        &plans[0],
                        &[],
                        &inputs(&app, &views[0]),
                    )
                    .unwrap();
                    let attached = doc7_attach(&plans[0]);
                    let parsed = parse_comments(&attached, &[]);
                    let (_, result) = output(&parsed, &promoted, &allocations, &external(&parsed)).unwrap();
                    assert!(result.documentation_failed());
                    assert_eq!(result.warnings, drafts);
                    assert_eq!(plans[0].index, saved.index);
                    assert_eq!(
                        plans[0].profile.fail_on_extraction_warnings,
                        saved.profile.fail_on_extraction_warnings
                    );
                    assert_eq!(
                        bytes,
                        paths
                            .iter()
                            .map(|path| std::fs::read(app.root.join(path)).unwrap())
                            .collect::<Vec<_>>()
                    );
                    assert!(!app.root.join("out").exists());
                }
            }

            #[test]
            fn doc10_resolver_publication_to_cli_profile_preserves_all_inputs() {
                use mizar_diagnostics::{
                    aggregator::BuildDiagnosticIndex,
                    failure_record::PipelinePhase,
                    render::{
                        DiagnosticRenderInput, DiagnosticSourceContext, RenderOptions,
                        render_diagnostics,
                    },
                    sink::{DiagnosticProducerScope, DiagnosticSink},
                };
                struct Portable;
                impl DiagnosticSourceContext for Portable {
                    fn path_for(&self, _: mizar_session::SourceId) -> Option<&str> {
                        None
                    }
                    fn source_key_for(&self, _: mizar_session::SourceId) -> String {
                        "portable".into()
                    }
                    fn line_text(&self, _: mizar_session::SourceId, _: u32) -> Option<&str> {
                        None
                    }
                    fn line_column(
                        &self,
                        _: mizar_session::SourceRange,
                    ) -> Option<mizar_session::LineColumnRange> {
                        None
                    }
                }
                let mut app = publication(&[("m.é%#", "Exact")]);
                document(&mut app, "::: Exact Missing\n");
                let (registry, workspace, mut plans, views) = context(&mut [&mut app]);
                let saved = plans[0].clone();
                let paths = std::iter::once("artifact-manifest.json".to_owned())
                    .chain(
                        app.manifest
                            .modules
                            .iter()
                            .flat_map(|entry| {
                                [
                                    Some(entry.artifact_file.clone()),
                                    entry.module_summary_file.clone(),
                                    Some(entry.source_file.clone()),
                                ]
                            })
                            .flatten(),
                    )
                    .chain(app.manifest.modules.iter().flat_map(|entry| {
                        entry
                            .proof_witnesses
                            .iter()
                            .map(|witness| witness.witness_path.clone())
                    }))
                    .collect::<Vec<_>>();
                let bytes = paths
                    .iter()
                    .map(|path| std::fs::read(app.root.join(path)).unwrap())
                    .collect::<Vec<_>>();
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let mut supplied = table(&app);
                supplied.pages[0].path = "p/é%#.html".into();
                let allocations = validate(&app, &imports, supplied).unwrap();
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                assert!(parsed.warnings.is_empty());
                let occurrences = [
                    occurrence(&parsed.blocks[0].text, "Exact", "Exact"),
                    occurrence(&parsed.blocks[0].text, "Missing", "Missing"),
                ];
                let result = resolve(&parsed, &imports, &allocations, &occurrences);
                assert_eq!(
                    result.references[0].outcome,
                    DocLinkOutcome::Linked {
                        href: "p/%C3%A9%25%23.html#m.%C3%A9%25%23".into()
                    }
                );
                assert!(!result.documentation_failed());
                let drafts = result.warnings.clone();
                let snapshot = drafts[0].source_snapshot();
                let aggregate = |drafts: Vec<DiagnosticDraft>| {
                    let mut sink = DiagnosticSink::new(DiagnosticProducerScope::new(
                        PipelinePhase::Documentation,
                        snapshot,
                        "doc10-resolver",
                    ));
                    for draft in drafts {
                        sink.emit(draft).unwrap();
                    }
                    BuildDiagnosticIndex::from_batches(snapshot, vec![sink.into_batch()]).unwrap()
                };
                let index = aggregate(drafts.iter().chain(&drafts).cloned().collect());
                let replay = aggregate(drafts.iter().rev().cloned().collect());
                assert_eq!(index.records(), replay.records());
                assert_eq!(index.len(), drafts.len());
                let output = render_diagnostics(DiagnosticRenderInput::new(
                    index.records(),
                    &Portable,
                    RenderOptions::plain(),
                ));
                assert!(output.contains("warning[W0412]"), "{output}");
                assert!(output.contains("warning[W0414]"), "{output}");
                assert!(output.contains("  --> documentation "), "{output}");
                assert!(output.contains("scope=\"section_index\""), "{output}");
                drop(parsed);
                drop(attached);
                plans[0].profile.fail_on_doc_warnings = true;
                plans[0].profile.include_private_docs = true;
                let promoted_imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let attached = doc7_attach(&plans[0]);
                let parsed = parse_comments(&attached, &[]);
                let result = resolve(&parsed, &promoted_imports, &allocations, &occurrences);
                assert!(result.documentation_failed());
                assert_eq!(result.warnings, drafts);
                assert_eq!(plans[0].index, saved.index);
                assert_eq!(
                    plans[0].profile.fail_on_extraction_warnings,
                    saved.profile.fail_on_extraction_warnings
                );
                assert_eq!(
                    bytes,
                    paths
                        .iter()
                        .map(|path| std::fs::read(app.root.join(path)).unwrap())
                        .collect::<Vec<_>>()
                );
                assert!(!app.root.join("out").exists());
            }
        }
    }

    mod doc13 {
        use super::*;
        use mizar_artifact::verified_artifact::{
            ExportVisibility, PublishedIdentityProjection, project_frontend_identity,
        };

        // Stored exports are structural fixtures. Genuine native publication is
        // independently exercised by Driver's snapshot publication owner tests.
        fn publication(package: &str, paths: [&[&str]; 2]) -> Publication {
            let mut publication = Publication::new(package, [":::\n", ":::\n"]);
            publication.artifacts[1] = publication.artifacts[0].clone();
            publication.manifest.modules[1].proof_witnesses =
                publication.manifest.modules[0].proof_witnesses.clone();
            for (index, components) in paths.into_iter().enumerate() {
                let artifact = &mut publication.artifacts[index];
                artifact.module.module_path = components.join(".");
                artifact.source_file = format!("src/{}.miz", components.join("/"));
                artifact.exports[0].export_kind = "theorem".into();
                publication.summaries[index].module = artifact.module.clone();
                publication.summaries[index]
                    .refresh_interface_hash()
                    .unwrap();
                let source = publication.root.join(&artifact.source_file);
                std::fs::create_dir_all(source.parent().unwrap()).unwrap();
                std::fs::write(source, ":::\n").unwrap();
            }
            publication.publish();
            publication
        }

        fn products(publication: &Publication) -> Vec<PublishedIdentityProjection> {
            publication
                .frontend
                .iter()
                .zip(&publication.artifacts)
                .map(|(frontend, artifact)| {
                    project_frontend_identity(frontend, artifact, publication.hash).unwrap()
                })
                .collect()
        }

        #[test]
        fn doc13_complete_exports_and_explicit_empty_products() {
            let mut app = publication("identity-complete", [&["single"], &["nested", "leaf"]]);
            let export = &mut app.artifacts[0].exports[0];
            export.fully_qualified_name = "exact.é%#".into();

            let mut reexport = export.clone();
            reexport.origin_id.push_str("-reexport");
            reexport.visibility = ExportVisibility::Reexported;
            app.artifacts[0].exports.push(reexport);
            app.artifacts[1].exports.clear();
            let (registry, workspace, plans, views) = context(&mut [&mut app]);
            let imports = authenticate_doc_imports(
                &registry,
                &workspace,
                &plans[0],
                &[],
                &inputs(&app, &views[0]),
            )
            .unwrap();
            let products = products(&app);
            let supplied = products.iter().collect::<Vec<_>>();
            let result =
                authenticate_doc_identities(&registry, &workspace, &imports, &[], &supplied).unwrap();
            assert_eq!(result.identities().len(), 2);
            for identity in result.identities() {
                let original = app
                    .artifacts
                    .iter()
                    .find(|artifact| artifact.module == identity.artifact().module)
                    .unwrap();
                assert_eq!(identity.artifact(), original);
                assert_eq!(identity.publication_hash(), app.hash);
                assert_eq!(
                    identity.kind_vocabulary_version(),
                    "resolver-symbol-kind-v1"
                );
            }
            assert_eq!(
                result.identities()[0].module_components(),
                ["nested", "leaf"]
            );
            assert!(result.identities()[0].artifact().exports.is_empty());
            assert_eq!(
                result.identities()[1].artifact().exports[0].rendered_signature,
                app.artifacts[0].exports[0].rendered_signature
            );
            assert!(authenticate_doc_identities(&registry, &workspace, &imports, &[], &[]).is_err());
            assert!(
                authenticate_doc_identities(&registry, &workspace, &imports, &[], &supplied[..1])
                    .is_err()
            );
        }

        #[test]
        fn doc13_duplicate_names_versions_and_permutations_preserve_full_identity() {
            let mut app = publication("identity-versions", [&["one"], &["two"]]);
            let mut dep = publication("identity-other-package", [&["one"], &["two"]]);
            let mut prior = publication("identity-other-package", [&["one"], &["two"]]);
            dep.manifest.package.package_version = Some("2.0.0+stored".into());
            for (artifact, summary) in dep.artifacts.iter_mut().zip(&mut dep.summaries) {
                artifact.module.package_version = dep.manifest.package.package_version.clone();
                summary.module = artifact.module.clone();
                summary.refresh_interface_hash().unwrap();
            }
            for publication in [&mut app, &mut dep, &mut prior] {
                let mut duplicate = publication.artifacts[0].exports[0].clone();
                duplicate.origin_id = "other-origin".into();
                duplicate.visibility = ExportVisibility::Reexported;
                publication.artifacts[0].exports.push(duplicate);
                publication.artifacts[0].exports.reverse();
            }
            let (_, _, _, prior_views) = context(&mut [&mut prior]);
            let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
            let plan = plans
                .iter()
                .find(|plan| plan.request.package == app.manifest.package)
                .unwrap();
            let inventory = [
                (&dep.manifest.package, dep.hash, dep.root.as_path()),
                (&prior.manifest.package, prior.hash, prior.root.as_path()),
            ];
            let imports = authenticate_doc_imports(
                &registry,
                &workspace,
                plan,
                &inventory,
                &inputs(&app, &views[0])
                    .into_iter()
                    .chain(inputs(&dep, &views[1]))
                    .chain(inputs(&prior, &prior_views[0]))
                    .collect::<Vec<_>>(),
            )
            .unwrap();
            let products = products(&app)
                .into_iter()
                .chain(products(&dep))
                .chain(products(&prior))
                .collect::<Vec<_>>();
            let forward = products.iter().collect::<Vec<_>>();
            let reverse = forward.iter().rev().copied().collect::<Vec<_>>();
            let first =
                authenticate_doc_identities(&registry, &workspace, &imports, &inventory, &forward)
                    .unwrap();
            let second =
                authenticate_doc_identities(&registry, &workspace, &imports, &inventory, &reverse)
                    .unwrap();
            assert_eq!(first, second);
            assert_eq!(first.identities().len(), 6);
            assert_eq!(
                first
                    .identities()
                    .iter()
                    .map(|identity| identity.artifact().exports.len())
                    .sum::<usize>(),
                9
            );
            assert!(
                first
                    .identities()
                    .windows(2)
                    .all(|pair| pair[0].artifact().module < pair[1].artifact().module)
            );
            assert!(
                first.identities().iter().all(|identity| identity
                    .artifact()
                    .module
                    .lockfile_identity
                    .is_none())
            );
            for identity in first.identities() {
                assert_eq!(
                    identity.publication_hash(),
                    if identity.artifact().module.package_id == app.manifest.package.package_id {
                        app.hash
                    } else if identity.artifact().module.package_version
                        == dep.manifest.package.package_version
                    {
                        dep.hash
                    } else {
                        prior.hash
                    }
                );
                assert!(identity.artifact().exports.windows(2).all(|pair| (
                    &pair[0].fully_qualified_name,
                    &pair[0].origin_id
                ) < (
                    &pair[1].fully_qualified_name,
                    &pair[1].origin_id
                )));
            }
        }

        #[test]
        fn doc13_exact_vocabulary_version_and_native_path_refusals() {
            let mut app = publication("identity-vocabulary", [&["one"], &["nested", "two"]]);
            let (_, _, _, _) = context(&mut [&mut app]);
            let frontend = &app.frontend[0];
            let original = &app.artifacts[0];
            let mut empty_display = original.clone();
            empty_display.exports[0].rendered_signature.clear();
            assert_eq!(
                project_frontend_identity(frontend, &empty_display, app.hash)
                    .unwrap()
                    .artifact()
                    .exports[0]
                    .rendered_signature,
                ""
            );
            assert!(mizar_artifact::verified_artifact::verified_artifact_json(&empty_display).is_err());
            for kind in [
                "predicate",
                "functor",
                "mode",
                "attribute",
                "structure",
                "selector",
                "registration",
                "theorem",
                "lemma",
                "algorithm",
                "scheme",
                "template",
                "synonym",
                "antonym",
                "redefinition",
                "builtin",
            ] {
                let mut artifact = original.clone();
                artifact.exports[0].export_kind = kind.into();
                assert_eq!(
                    project_frontend_identity(frontend, &artifact, app.hash)
                        .unwrap()
                        .artifact()
                        .exports[0]
                        .export_kind,
                    kind
                );
            }
            for kind in ["Theorem", "THEOREM", "unknown", ""] {
                let mut artifact = original.clone();
                artifact.exports[0].export_kind = kind.into();
                assert!(project_frontend_identity(frontend, &artifact, app.hash).is_none());
            }
            for version in [(1, 0), (1, 1), (1, 3), (2, 0)] {
                let mut artifact = original.clone();
                artifact.schema_version =
                    mizar_artifact::store::SchemaVersion::new(version.0, version.1);
                assert!(project_frontend_identity(frontend, &artifact, app.hash).is_none());
            }
            for path in ["", "one..two", "one/else", "é", "One.é"] {
                let mut changed = frontend.clone();
                changed.source.module_path = ModulePath::new(path);
                assert!(changed.source.module_path.components().is_none());
                let mut artifact = original.clone();
                artifact.module.module_path = path.into();
                artifact.source_file = changed.source.normalized_path.as_str().into();
                assert!(project_frontend_identity(&changed, &artifact, app.hash).is_none());
            }
            let mut changed = frontend.clone();
            changed.source.module_path = ModulePath::new("valid.different");
            let mut artifact = original.clone();
            artifact.module.module_path = "valid.different".into();
            assert!(project_frontend_identity(&changed, &artifact, app.hash).is_none());
            for field in 0..5 {
                let mut artifact = original.clone();
                match field {
                    0 => artifact.source_file = "src/foreign.miz".into(),
                    1 => artifact.module.package_id = "foreign".into(),
                    2 => artifact.source_hash = mizar_session::hash_text("foreign"),
                    3 => artifact.module.package_version = None,
                    _ => artifact.provenance.captured_source = None,
                }
                assert!(project_frontend_identity(frontend, &artifact, app.hash).is_none());
            }
        }

        #[test]
        fn doc13_authentication_refuses_forged_duplicate_stale_and_reader_failures() {
            let mut app = publication("identity-refusals", [&["one"], &["two"]]);
            app.artifacts[1].exports.clear();
            let (registry, workspace, plans, views) = context(&mut [&mut app]);
            let imports = authenticate_doc_imports(
                &registry,
                &workspace,
                &plans[0],
                &[],
                &inputs(&app, &views[0]),
            )
            .unwrap();
            let products = products(&app);
            let mut supplied = products.iter().collect::<Vec<_>>();
            supplied.push(&products[0]);
            assert!(
                authenticate_doc_identities(&registry, &workspace, &imports, &[], &supplied).is_err()
            );
            supplied.pop();
            let mut foreign = publication("foreign-identity", [&["one"], &["two"]]);
            let _ = context(&mut [&mut foreign]);
            let foreign_products = self::products(&foreign);
            assert!(
                authenticate_doc_identities(
                    &registry,
                    &workspace,
                    &imports,
                    &[],
                    &[&products[0], &products[1], &foreign_products[0]]
                )
                .is_err()
            );
            for field in 0..3 {
                let mut artifact = app.artifacts[0].clone();
                let hash = if field == 0 {
                    mizar_session::hash_text("forged publication")
                } else {
                    app.hash
                };
                if field == 1 {
                    artifact.exports[0].rendered_signature.push_str("forged");
                }
                if field == 2 {
                    artifact.verified_at = Some("forged provenance".into());
                }
                let forged = project_frontend_identity(&app.frontend[0], &artifact, hash).unwrap();
                assert!(
                    authenticate_doc_identities(
                        &registry,
                        &workspace,
                        &imports,
                        &[],
                        &[&forged, &products[1]]
                    )
                    .is_err()
                );
            }
            let manifest_path = app.root.join("artifact-manifest.json");
            let bytes = std::fs::read(&manifest_path).unwrap();
            std::fs::write(&manifest_path, b"{}").unwrap();
            assert!(
                authenticate_doc_identities(&registry, &workspace, &imports, &[], &supplied).is_err()
            );
            std::fs::write(&manifest_path, &bytes).unwrap();
            let snapshot = registry.get(plans[0].snapshot).unwrap();
            let input = SnapshotInput {
                workspace_root: snapshot.workspace_root,
                source_versions: snapshot.source_versions,
                dependency_artifacts: snapshot.dependency_artifacts,
                lockfile_hash: snapshot.lockfile_hash,
                toolchain: snapshot.toolchain,
                verifier_config_hash: mizar_session::hash_text("new snapshot"),
            };
            registry
                .create_snapshot(plans[0].build_request, input)
                .unwrap();
            assert!(
                authenticate_doc_identities(&registry, &workspace, &imports, &[], &supplied).is_err()
            );
        }
        mod destinations {
            use super::*;
            use mizar_doc::allocations::*;

            const SPEC: &str = "allocation-spec";

            pub(super) fn fixture(paths: [&[&str]; 2]) -> Publication {
                let mut app = publication("destination-allocation", paths);
                for (index, (artifact, summary)) in
                    app.artifacts.iter_mut().zip(&mut app.summaries).enumerate()
                {
                    artifact.exports[0].fully_qualified_name = format!("exact.Item{index}");
                    summary.exported_labels.clear();
                    summary.exported_labels.push(
                        mizar_artifact::module_summary::ExportedLabelSummary {
                            origin_id: format!("label-{index}"),
                            label: format!("Item{index}"),
                            owner_fully_qualified_name: artifact.exports[0]
                                .fully_qualified_name
                                .clone(),
                            visibility: "public".into(),
                            source_range: artifact.exports[0].source_range,
                            target_kind: "theorem".into(),
                        },
                    );
                    summary.refresh_interface_hash().unwrap();
                }
                app
            }

            fn authenticated(
                app: &mut Publication,
            ) -> (AuthenticatedDocImports, AuthenticatedDocIdentities) {
                for summary in &mut app.summaries {
                    summary.refresh_interface_hash().unwrap();
                }
                let (registry, workspace, plans, views) = context(&mut [&mut *app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(app, &views[0]),
                )
                .unwrap();
                let products = products(app);
                let identities = authenticate_doc_identities(
                    &registry,
                    &workspace,
                    &imports,
                    &[],
                    &products.iter().collect::<Vec<_>>(),
                )
                .unwrap();
                (imports, identities)
            }

            pub(super) fn auxiliary(app: &Publication) -> DocAllocationTable {
                DocAllocationTable {
                    output_root: app.root.join("site").join(format!(
                        "v{}",
                        app.manifest.package.package_version.as_ref().unwrap()
                    )),
                    coverage: DocImportCoverage::Complete,
                    pages: vec![],
                    sections: None,
                }
            }

            fn allocate(
                app: &Publication,
                inputs: &AuthenticatedDocImports,
                identities: &AuthenticatedDocIdentities,
                table: DocAllocationTable,
            ) -> Result<DocDestinationAllocations, DocBuildError> {
                allocate_doc_destinations(inputs, identities, &app.root.join("site"), SPEC, table)
            }

            fn page(path: &str) -> DocPageAllocation {
                DocPageAllocation {
                    path: path.into(),
                    module: None,
                    items: vec![],
                    section_ids: vec![],
                }
            }

            #[test]
            fn doc13_package_modules_exact_order_empty_exports_and_dependency_exclusion() {
                use mizar_doc::render::package_modules_template_fragment;

                let mut app = fixture([&["zed"], &["nested", "two"]]);
                app.artifacts[1].exports.clear();
                app.summaries[1].exported_labels.clear();
                app.summaries[1].refresh_interface_hash().unwrap();
                let mut dep = publication("modules-dependency", [&["dependency"], &["other"]]);
                for artifact in &mut dep.artifacts {
                    artifact.exports.clear();
                }
                let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
                let plan = plans
                    .iter()
                    .find(|plan| plan.request.package == app.manifest.package)
                    .unwrap();
                let inventory = [(&dep.manifest.package, dep.hash, dep.root.as_path())];
                let imported = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    plan,
                    &inventory,
                    &inputs(&app, &views[0])
                        .into_iter()
                        .chain(inputs(&dep, &views[1]))
                        .collect::<Vec<_>>(),
                )
                .unwrap();
                let products = products(&app)
                    .into_iter()
                    .chain(products(&dep))
                    .collect::<Vec<_>>();
                let identities = authenticate_doc_identities(
                    &registry,
                    &workspace,
                    &imported,
                    &inventory,
                    &products.iter().rev().collect::<Vec<_>>(),
                )
                .unwrap();
                let mut table = auxiliary(&app);
                table.pages.extend(["package.html", "guide/deep/é%&.html"].map(page));
                let destinations = allocate(&app, &imported, &identities, table).unwrap();
                let before = (plan.clone(), imported.clone(), destinations.clone());
                for _ in 0..2 {
                    for (containing_page, expected) in [
                        (
                            "package.html",
                            "<section class=\"mizar-modules\"><h2>Modules</h2><ul><li><a href=\"nested/two.html\">nested.two</a></li>\n<li><a href=\"zed/index.html\">zed</a></li>\n</ul></section>\n",
                        ),
                        (
                            "guide/deep/é%&.html",
                            "<section class=\"mizar-modules\"><h2>Modules</h2><ul><li><a href=\"../../nested/two.html\">nested.two</a></li>\n<li><a href=\"../../zed/index.html\">zed</a></li>\n</ul></section>\n",
                        ),
                    ] {
                        assert_eq!(
                            package_modules_template_fragment(
                                plan,
                                &imported,
                                &destinations,
                                SPEC,
                                containing_page,
                            )
                            .unwrap(),
                            expected,
                        );
                    }
                }
                assert_eq!((plan, &imported, &destinations), (&before.0, &before.1, &before.2));

                let root_only = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    plan,
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                assert!(package_modules_template_fragment(
                    plan,
                    &root_only,
                    &destinations,
                    SPEC,
                    "package.html",
                )
                .is_err());
            }

            #[test]
            fn doc13_package_modules_refuses_foreign_tampered_or_unready_bindings() {
                use mizar_doc::render::package_modules_template_fragment;

                let mut app = fixture([&["one"], &["nested", "two"]]);
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let plan = &plans[0];
                let imported = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    plan,
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let products = products(&app);
                let identities = authenticate_doc_identities(
                    &registry,
                    &workspace,
                    &imported,
                    &[],
                    &products.iter().collect::<Vec<_>>(),
                )
                .unwrap();
                let destinations = allocate(&app, &imported, &identities, auxiliary(&app)).unwrap();
                for mutation in 0..7 {
                    let mut tampered = plan.clone();
                    match mutation {
                        0 => tampered.request.package.package_id.push_str("-foreign"),
                        1 => tampered.profile.include_private_docs = true,
                        2 => tampered.request.output_dir.push("foreign"),
                        3 => tampered.index.modules.clear(),
                        4 => tampered.index.package_version.push_str("-foreign"),
                        5 => tampered.manifest.manifest.modules.reverse(),
                        _ => tampered.index.modules.values_mut().next().unwrap().exports.clear(),
                    }
                    assert!(package_modules_template_fragment(
                        &tampered,
                        &imported,
                        &destinations,
                        SPEC,
                        "one/index.html",
                    )
                    .is_err(), "plan mutation {mutation}");
                }
                for (specification, containing_page) in [
                    ("foreign-spec", "one/index.html"),
                    (SPEC, "missing.html"),
                    (SPEC, "nested/index.html"),
                    (SPEC, "one/index.html#foreign"),
                    (SPEC, "../index.html"),
                ] {
                    assert!(package_modules_template_fragment(
                        plan,
                        &imported,
                        &destinations,
                        specification,
                        containing_page,
                    )
                    .is_err());
                }
            }

            #[test]
            fn doc13_package_modules_available_empty_rows() {
                use mizar_doc::render::package_modules_template_fragment;

                let mut app = fixture([&["one"], &["two"]]);
                let (registry, workspace, plans, _) = context(&mut [&mut app]);
                app.manifest.modules.clear();
                app.artifacts.clear();
                app.summaries.clear();
                app.publish();
                let mut request = plans[0].request.clone();
                request.expected_manifest_hash = app.hash;
                let plans = build_doc_plans(
                    &registry,
                    plans[0].build_request,
                    plans[0].snapshot,
                    &workspace,
                    &DocBuildRequest {
                        profile: plans[0].profile.clone(),
                        publications: vec![request],
                    },
                )
                .unwrap();
                let imported =
                    authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &[]).unwrap();
                let identities =
                    authenticate_doc_identities(&registry, &workspace, &imported, &[], &[]).unwrap();
                let mut table = auxiliary(&app);
                table.pages.push(page("package.html"));
                let destinations = allocate(&app, &imported, &identities, table).unwrap();
                for _ in 0..2 {
                    assert_eq!(
                        package_modules_template_fragment(
                            &plans[0],
                            &imported,
                            &destinations,
                            SPEC,
                            "package.html",
                        )
                        .unwrap(),
                        "<section class=\"mizar-modules\"><h2>Modules</h2><ul></ul></section>\n",
                    );
                }
            }

            #[test]
            fn doc13_search_golden_identity_order_escaping_and_permutations() {
                use mizar_doc::{
                    comments::attach_comments, markdown::parse_comments,
                    render::canonical_search_json,
                };
                for lock in [None, Some("stored-lock")] {
                    let mut app = fixture([&["zed"], &["nested", "leaf"]]);
                    app.manifest.package.lockfile_identity = lock.map(str::to_owned);
                    for (index, (artifact, summary)) in
                        app.artifacts.iter_mut().zip(&mut app.summaries).enumerate()
                    {
                        artifact.module.lockfile_identity = lock.map(str::to_owned);
                        summary.module = artifact.module.clone();
                        artifact.exports[0].origin_id = ["first", "second"][index].into();
                        artifact.exports[0].fully_qualified_name = "exact.é/\"\\".into();
                        artifact.exports[0].rendered_signature = if index == 0 {
                            (0u8..32).map(char::from).collect::<String>() + "é/\"\\"
                        } else {
                            "second signature".into()
                        };
                        artifact.exports[0].visibility = if index == 0 {
                            ExportVisibility::Reexported
                        } else {
                            ExportVisibility::Public
                        };
                        summary.exported_labels[0].owner_fully_qualified_name =
                            artifact.exports[0].fully_qualified_name.clone();
                        summary.exported_labels[0].label = "é%#~".into();
                        summary.exported_labels[0].origin_id =
                            artifact.exports[0].origin_id.clone();
                        summary.refresh_interface_hash().unwrap();
                    }
                    let mut earlier = app.artifacts[1].exports[0].clone();
                    earlier.origin_id = "earlier".into();
                    earlier.fully_qualified_name = "aaa.earlier".into();
                    let mut label = app.summaries[1].exported_labels[0].clone();
                    label.origin_id = earlier.origin_id.clone();
                    label.owner_fully_qualified_name = earlier.fully_qualified_name.clone();
                    label.label = "Earlier".into();
                    app.artifacts[1].exports.push(earlier);
                    app.summaries[1].exported_labels.push(label);
                    app.summaries[1].refresh_interface_hash().unwrap();
                    let (registry, workspace, mut plans, views) = context(&mut [&mut app]);
                    let mut request = plans[0].request.clone();
                    request.output_dir = auxiliary(&app).output_root;
                    plans = build_doc_plans(
                        &registry,
                        plans[0].build_request,
                        plans[0].snapshot,
                        &workspace,
                        &DocBuildRequest {
                            profile: plans[0].profile.clone(),
                            publications: vec![request],
                        },
                    )
                    .unwrap();
                    let producers = inputs(&app, &views[0]);
                    let imports =
                        authenticate_doc_imports(&registry, &workspace, &plans[0], &[], &producers)
                            .unwrap();
                    let products = products(&app);
                    let identities = authenticate_doc_identities(
                        &registry,
                        &workspace,
                        &imports,
                        &[],
                        &products.iter().collect::<Vec<_>>(),
                    )
                    .unwrap();
                    let destinations =
                        allocate(&app, &imports, &identities, auxiliary(&app)).unwrap();
                    let attached = app
                        .artifacts
                        .iter()
                        .map(|a| attach_comments(&plans[0], &a.module, None).unwrap())
                        .collect::<Vec<_>>();
                    let parsed = attached
                        .iter()
                        .map(|a| parse_comments(a, &[]))
                        .collect::<Vec<_>>();
                    let original = (
                        plans[0].clone(),
                        imports.clone(),
                        identities.clone(),
                        destinations.clone(),
                        format!("{parsed:?}"),
                    );
                    let lock = lock.map_or("null".to_owned(), |s| format!("\"{s}\""));
                    let hash = app.hash.to_lower_hex();
                    let expected = format!(
                        concat!(
                            "{{\"format_version\":1,\"package_version\":\"1.0.0-test\",\"items\":[",
                            "{{\"identity\":[\"destination-allocation\",\"1.0.0-test\",{},[\"nested\",\"leaf\"],\"2026\",\"earlier\",\"{}\"],",
                            "\"fqn\":\"aaa.earlier\",\"kind\":\"theorem\",\"summary\":null,\"signature\":\"second signature\",\"href\":\"nested/leaf/items/Earlier.html#aaa.earlier\"}},",
                            "{{\"identity\":[\"destination-allocation\",\"1.0.0-test\",{},[\"nested\",\"leaf\"],\"2026\",\"second\",\"{}\"],",
                            "\"fqn\":\"exact.é/\\\"\\\\\",\"kind\":\"theorem\",\"summary\":null,\"signature\":\"second signature\",\"href\":\"nested/leaf/items/~c3~a9~25~23~7e.html#exact.%C3%A9%2F%22%5C\"}},",
                            "{{\"identity\":[\"destination-allocation\",\"1.0.0-test\",{},[\"zed\"],\"2026\",\"first\",\"{}\"],",
                            "\"fqn\":\"exact.é/\\\"\\\\\",\"kind\":\"theorem\",\"summary\":null,\"signature\":\"",
                            "\\u0000\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007\\u0008\\u0009\\u000a\\u000b\\u000c\\u000d\\u000e\\u000f",
                            "\\u0010\\u0011\\u0012\\u0013\\u0014\\u0015\\u0016\\u0017\\u0018\\u0019\\u001a\\u001b\\u001c\\u001d\\u001e\\u001fé/\\\"\\\\\",",
                            "\"href\":\"zed/items/~c3~a9~25~23~7e.html#exact.%C3%A9%2F%22%5C\"}}]}}\n"
                        ),
                        lock, hash, lock, hash, lock, hash
                    );
                    for reverse in [false, true] {
                        let mut producers = producers.clone();
                        let mut supplied = products.iter().collect::<Vec<_>>();
                        let mut comments = parsed.iter().collect::<Vec<_>>();
                        if reverse {
                            producers.reverse();
                            supplied.reverse();
                            comments.reverse();
                        }
                        let imports = authenticate_doc_imports(
                            &registry,
                            &workspace,
                            &plans[0],
                            &[],
                            &producers,
                        )
                        .unwrap();
                        let identities = authenticate_doc_identities(
                            &registry,
                            &workspace,
                            &imports,
                            &[],
                            &supplied,
                        )
                        .unwrap();
                        let result = canonical_search_json(
                            &registry,
                            &workspace,
                            &[],
                            &imports,
                            &identities,
                            &comments,
                            (&destinations, SPEC),
                        )
                        .unwrap();
                        assert_eq!(result.as_bytes(), expected.as_bytes());
                        if let Some(path) = std::env::var_os("ENTRY304_SEARCH_WITNESS") {
                            std::fs::write(path, &result).unwrap();
                        }
                    }
                    assert_eq!(
                        (
                            &plans[0],
                            &imports,
                            &identities,
                            &destinations,
                            format!("{parsed:?}")
                        ),
                        (
                            &original.0,
                            &original.1,
                            &original.2,
                            &original.3,
                            original.4
                        )
                    );
                }
            }

            #[test]
            fn doc13_search_empty_dependency_exclusion_and_complete_module_inputs() {
                use mizar_doc::{
                    comments::attach_comments, markdown::parse_comments,
                    render::canonical_search_json,
                };
                for empty in [false, true] {
                    let mut app = fixture([&["one"], &["two"]]);
                    app.artifacts[1].exports.clear();
                    app.summaries[1].exported_labels.clear();
                    if empty {
                        app.artifacts[0].exports.clear();
                        app.summaries[0].exported_labels.clear();
                    }
                    for summary in &mut app.summaries {
                        summary.refresh_interface_hash().unwrap();
                    }
                    let mut dep = publication("search-dependency", [&["dep"], &["other"]]);
                    for (artifact, summary) in dep.artifacts.iter().zip(&mut dep.summaries) {
                        let export = &artifact.exports[0];
                        summary.exported_labels = vec![
                            mizar_artifact::module_summary::ExportedLabelSummary {
                                origin_id: export.origin_id.clone(),
                                label: "DependencyItem".into(),
                                owner_fully_qualified_name: export.fully_qualified_name.clone(),
                                visibility: "public".into(),
                                source_range: export.source_range,
                                target_kind: "theorem".into(),
                            },
                        ];
                        summary.refresh_interface_hash().unwrap();
                    }
                    let (registry, workspace, mut plans, views) =
                        context(&mut [&mut app, &mut dep]);
                    let dependency_plan = plans[1].clone();
                    let mut request = plans[0].request.clone();
                    request.output_dir = auxiliary(&app).output_root;
                    plans = build_doc_plans(
                        &registry,
                        plans[0].build_request,
                        plans[0].snapshot,
                        &workspace,
                        &DocBuildRequest {
                            profile: plans[0].profile.clone(),
                            publications: vec![request],
                        },
                    )
                    .unwrap();
                    let inventory = [(&dep.manifest.package, dep.hash, dep.root.as_path())];
                    let producers = inputs(&app, &views[0])
                        .into_iter()
                        .chain(inputs(&dep, &views[1]))
                        .collect::<Vec<_>>();
                    let imports = authenticate_doc_imports(
                        &registry, &workspace, &plans[0], &inventory, &producers,
                    )
                    .unwrap();
                    let products = products(&app)
                        .into_iter()
                        .chain(products(&dep))
                        .collect::<Vec<_>>();
                    let identities = authenticate_doc_identities(
                        &registry,
                        &workspace,
                        &imports,
                        &inventory,
                        &products.iter().collect::<Vec<_>>(),
                    )
                    .unwrap();
                    let destinations =
                        allocate(&app, &imports, &identities, auxiliary(&app)).unwrap();
                    let attached = app
                        .artifacts
                        .iter()
                        .map(|a| attach_comments(&plans[0], &a.module, None).unwrap())
                        .collect::<Vec<_>>();
                    let parsed = attached
                        .iter()
                        .map(|a| parse_comments(a, &[]))
                        .collect::<Vec<_>>();
                    let comments = parsed.iter().collect::<Vec<_>>();
                    let render = |comments: &[&mizar_doc::markdown::ParsedComments<'_, '_>]| {
                        canonical_search_json(
                            &registry,
                            &workspace,
                            &inventory,
                            &imports,
                            &identities,
                            comments,
                            (&destinations, SPEC),
                        )
                    };
                    let result = render(&comments).unwrap();
                    assert!(!result.contains("search-dependency"));
                    if empty {
                        assert_eq!(
                            result,
                            "{\"format_version\":1,\"package_version\":\"1.0.0-test\",\"items\":[]}\n"
                        );
                    } else {
                        assert_eq!(result.matches("\"identity\"").count(), 1);
                        assert!(result.contains("\"fqn\":\"exact.Item0\""));
                    }
                    assert!(render(&comments[..1]).is_err());
                    assert!(render(&[comments[0], comments[0]]).is_err());
                    let foreign =
                        attach_comments(&dependency_plan, &dep.artifacts[0].module, None).unwrap();
                    let foreign = parse_comments(&foreign, &[]);
                    assert!(render(&[&foreign, comments[1]]).is_err());
                    assert!(
                        canonical_search_json(
                            &registry,
                            &workspace,
                            &[],
                            &imports,
                            &identities,
                            &comments,
                            (&destinations, SPEC)
                        )
                        .is_err()
                    );
                    assert!(
                        canonical_search_json(
                            &registry,
                            &workspace,
                            &inventory,
                            &imports,
                            &identities,
                            &comments,
                            (&destinations, "foreign-spec")
                        )
                        .is_err()
                    );
                    let mut altered = plans[0].clone();
                    for mutation in 0..5 {
                        altered.clone_from(&plans[0]);
                        match mutation {
                            0 => altered.profile.include_private_docs = true,
                            1 => {
                                altered.request.expected_manifest_hash =
                                    mizar_session::hash_text("foreign publication")
                            }
                            2 => {
                                altered.index.modules.values_mut().next().unwrap().exports =
                                    dep.artifacts[0].exports.clone()
                            }
                            3 => altered.request.output_dir.push("foreign"),
                            _ => {
                                altered
                                    .index
                                    .modules
                                    .values_mut()
                                    .next()
                                    .unwrap()
                                    .comment_projection = mizar_artifact::store::CanonicalJson::Null
                            }
                        }
                        let foreign =
                            attach_comments(&altered, &app.artifacts[0].module, None).unwrap();
                        let foreign = parse_comments(&foreign, &[]);
                        assert!(
                            render(&[&foreign, comments[1]]).is_err(),
                            "mutation {mutation}"
                        );
                    }
                    let snapshot = registry.get(plans[0].snapshot).unwrap();
                    registry
                        .create_snapshot(
                            plans[0].build_request,
                            SnapshotInput {
                                workspace_root: snapshot.workspace_root,
                                source_versions: snapshot.source_versions,
                                dependency_artifacts: snapshot.dependency_artifacts,
                                lockfile_hash: snapshot.lockfile_hash,
                                toolchain: snapshot.toolchain,
                                verifier_config_hash: mizar_session::hash_text("stale search"),
                            },
                        )
                        .unwrap();
                    assert!(render(&comments).is_err());
                }
            }

            #[test]
            fn doc13_search_shared_item_summaries_and_recovery_preserve_inputs() {
                use mizar_artifact::{comment_projection::*, store::CanonicalJson as J};
                use mizar_doc::{
                    comments::attach_comments,
                    markdown::parse_comments,
                    render::{canonical_search_json, search_summaries},
                };
                for (body, expected, recovery) in [
                    ("", "null", 0),
                    ("", "null", 3),
                    (":::\n", "\"\"", 0),
                    ("::: <script>raw & failed</script>\n", "\"\"", 2),
                    ("::: Alpha\n", "\"Alpha\"", 0),
                    ("::: Alpha\n", "\"\"", 1),
                    (
                        "::: <script>raw & failed</script>\n\n::: **kept** / λ\n",
                        "\"kept / λ\"",
                        2,
                    ),
                    (
                        "::: raw map recovery\n\n::: **kept** / λ\n",
                        "\"kept / λ\"",
                        1,
                    ),
                ] {
                    let text = format!("::: module\nbegin\n{body}theorem T: thesis;");
                    let mut app = fixture([&["one"], &["two"]]);
                    app.without_comment_projection = recovery == 3;
                    std::fs::write(app.root.join(&app.artifacts[0].source_file), &text).unwrap();
                    let artifact = &mut app.artifacts[0];
                    artifact.source_hash = mizar_session::hash_text(&text);
                    let lexical = mizar_lexer::preprocess_source_for_lexing(&text).lexical_text;
                    artifact.exports[0].source_range =
                        mizar_artifact::module_summary::SourceRangeSummary {
                            start_byte: lexical.find("theorem").unwrap() as u64,
                            end_byte: lexical.len() as u64,
                        };
                    app.summaries[0].source_hash = artifact.source_hash;
                    app.summaries[0].exported_labels[0].source_range =
                        artifact.exports[0].source_range;
                    let (registry, workspace, mut plans, views) = context(&mut [&mut app]);
                    if recovery != 3 {
                        // Add the original item's landmark to the genuine published comment product.
                        let start = text.find("theorem").unwrap();
                        let commented = CommentedArtifact {
                            artifact: app.artifacts[0].clone(),
                            comments: doc7_projection(
                                &text,
                                vec![doc7_landmark(
                                    "TheoremItem",
                                    start,
                                    text.len(),
                                    None,
                                    Some(&app.artifacts[0].exports[0]),
                                )],
                            ),
                        };
                        let entry = &mut app.manifest.modules[0];
                        let write = write_published_artifact(
                            &app.root,
                            &PublishedArtifactPath::new(&entry.artifact_file).unwrap(),
                            &commented_artifact_json(&commented).unwrap(),
                            &artifact_hash_domain(
                                COMMENTED_ARTIFACT_SCHEMA_FAMILY,
                                COMMENTED_ARTIFACT_SCHEMA_VERSION,
                            ),
                            &mizar_artifact::comment_projection::artifact_hash_excluded_paths(),
                        )
                        .unwrap();
                        entry.artifact_hash.digest = write.artifact_hash;
                        entry.interface_hash.digest = commented.compute_interface_hash().unwrap();
                        entry.implementation_hash.digest =
                            commented.compute_implementation_hash().unwrap();
                        app.hash = write_manifest_file(&app.root, &app.manifest)
                            .unwrap()
                            .artifact_hash;
                    }
                    let mut request = plans[0].request.clone();
                    request.expected_manifest_hash = app.hash;
                    request.output_dir = auxiliary(&app).output_root;
                    plans = build_doc_plans(
                        &registry,
                        plans[0].build_request,
                        plans[0].snapshot,
                        &workspace,
                        &DocBuildRequest {
                            profile: plans[0].profile.clone(),
                            publications: vec![request],
                        },
                    )
                    .unwrap();
                    let imports = authenticate_doc_imports(
                        &registry,
                        &workspace,
                        &plans[0],
                        &[],
                        &inputs(&app, &views[0]),
                    )
                    .unwrap();
                    let products = products(&app);
                    let identities = authenticate_doc_identities(
                        &registry,
                        &workspace,
                        &imports,
                        &[],
                        &products.iter().collect::<Vec<_>>(),
                    )
                    .unwrap();
                    let destinations =
                        allocate(&app, &imports, &identities, auxiliary(&app)).unwrap();
                    let mut attached =
                        attach_comments(&plans[0], &app.artifacts[0].module, None).unwrap();
                    let mut faulty = attached
                        .blocks
                        .get(1)
                        .map_or(J::Null, |block| block.lines[0].clone());
                    if matches!(recovery, 1 | 2) || body.contains("Alpha") {
                        let J::Array(fields) = &mut faulty else {
                            panic!("row")
                        };
                        let J::String(raw) = &fields[2] else {
                            panic!("raw")
                        };
                        fields[1] = doc7_range(1, if recovery == 2 { 1 } else { 1 + raw.len() });
                        if matches!(recovery, 1 | 2) {
                            attached.blocks[1].lines[0] = &faulty;
                        }
                    }
                    let parsed = parse_comments(&attached, &[]);
                    let other = attach_comments(&plans[0], &app.artifacts[1].module, None).unwrap();
                    let other = parse_comments(&other, &[]);
                    let before = (
                        plans[0].clone(),
                        format!("{attached:?}{parsed:?}"),
                        parsed.warnings.clone(),
                    );
                    if recovery == 3 {
                        assert!(!parsed.available());
                        assert!(
                            canonical_search_json(
                                &registry,
                                &workspace,
                                &[],
                                &imports,
                                &identities,
                                &[&parsed, &other],
                                (&destinations, SPEC)
                            )
                            .is_err()
                        );
                        continue;
                    }
                    let shared = search_summaries(&parsed).unwrap();
                    assert_eq!(shared.len(), 1);
                    assert_eq!(
                        shared[0].1.as_deref(),
                        (expected != "null").then(|| expected.trim_matches('"'))
                    );
                    let result = canonical_search_json(
                        &registry,
                        &workspace,
                        &[],
                        &imports,
                        &identities,
                        &[&parsed, &other],
                        (&destinations, SPEC),
                    )
                    .unwrap();
                    assert!(
                        result.contains(&format!("\"summary\":{expected},")),
                        "{result}"
                    );
                    if matches!(recovery, 1 | 2) {
                        assert!(parsed.blocks.iter().any(|b| b.fallback));
                        assert!(doc8_codes(&parsed.warnings).contains(&"W0411".into()));
                    }
                    assert_eq!(
                        (
                            &plans[0],
                            format!("{attached:?}{parsed:?}"),
                            &parsed.warnings
                        ),
                        (&before.0, before.1, &before.2)
                    );
                    if recovery == 0 && body.contains("Alpha") {
                        let mut failed_attached =
                            attach_comments(&plans[0], &app.artifacts[0].module, None).unwrap();
                        failed_attached.blocks[1].lines[0] = &faulty;
                        let failed = parse_comments(&failed_attached, &[]);
                        assert!(failed.blocks[1].fallback);
                        let warning = failed
                            .warnings
                            .iter()
                            .find(|warning| warning.code().to_string() == "W0411")
                            .unwrap();
                        let compose = |candidate: &_| {
                            canonical_search_json(
                                &registry,
                                &workspace,
                                &[],
                                &imports,
                                &identities,
                                &[candidate, &other],
                                (&destinations, SPEC),
                            )
                        };
                        for mutation in 0..3 {
                            let mut candidate = parse_comments(&attached, &[]);
                            candidate.warnings.push(warning.clone());
                            match mutation {
                                0 => {}
                                1 => candidate.blocks[1].fallback = true,
                                _ => {
                                    candidate.blocks[1] =
                                        parse_comments(&failed_attached, &[]).blocks.remove(1);
                                }
                            }
                            let before =
                                format!("{attached:?}{candidate:?}{failed_attached:?}{failed:?}");
                            if mutation == 0 {
                                assert_eq!(
                                    search_summaries(&candidate).unwrap()[0].1.as_deref(),
                                    Some("Alpha")
                                );
                                assert!(
                                    compose(&candidate)
                                        .unwrap()
                                        .contains("\"summary\":\"Alpha\",")
                                );
                            } else {
                                assert!(compose(&candidate).is_err(), "mutation {mutation}");
                                assert!(
                                    search_summaries(&candidate).is_err(),
                                    "mutation {mutation}"
                                );
                            }
                            assert_eq!(
                                format!("{attached:?}{candidate:?}{failed_attached:?}{failed:?}"),
                                before
                            );
                        }
                    }
                    let mut unavailable = parse_comments(&attached, &[]);
                    unavailable.blocks.clear();
                    assert!(
                        canonical_search_json(
                            &registry,
                            &workspace,
                            &[],
                            &imports,
                            &identities,
                            &[&unavailable, &other],
                            (&destinations, SPEC)
                        )
                        .is_err()
                    );
                }
            }

            mod auxiliary {
                use super::*;
                use mizar_artifact::store::CanonicalJson as AJ;
                use serde_json::Value as J;
                use mizar_doc::{
                    comments::attach_comments,
                    links::DocReferenceClassification as C,
                    markdown::{ParsedComments, parse_comments},
                    render::canonical_auxiliary_json,
                };

                struct Fixture {
                    app: Publication,
                    registry: SnapshotRegistry,
                    workspace: WorkspaceRoot,
                    plan: DocBuildPlan,
                    imports: AuthenticatedDocImports,
                    identities: AuthenticatedDocIdentities,
                    sources: AuthenticatedDocSources,
                    direct: AuthenticatedDocDirectBy,
                    destinations: DocDestinationAllocations,
                }

                impl Fixture {
                    fn new(texts: [&str; 2], unavailable: bool) -> Self {
                        let mut app = fixture([&["one"], &["two"]]);
                        app.without_comment_projection = unavailable;
                        if texts.iter().any(|text| !text.contains(":::")) {
                            let _ = context(&mut [&mut app]);
                        }
                        for (index, text) in texts.into_iter().enumerate() {
                            std::fs::write(app.root.join(&app.artifacts[index].source_file), text)
                                .unwrap();
                            let artifact = &mut app.artifacts[index];
                            artifact.source_hash = mizar_session::hash_text(text);
                            let lexical = mizar_lexer::preprocess_source_for_lexing(text).lexical_text;
                            artifact.exports[0].source_range.start_byte =
                                lexical.find("theorem").unwrap() as u64;
                            artifact.exports[0].source_range.end_byte = lexical.len() as u64;
                            app.summaries[index].source_hash = artifact.source_hash;
                            app.summaries[index].exported_labels[0].source_range =
                                artifact.exports[0].source_range;
                            app.summaries[index].exported_labels[0].label = "Item0".into();
                            app.summaries[index].refresh_interface_hash().unwrap();
                        }
                        let (registry, workspace, plans, views) = context(&mut [&mut app]);
                        for (index, text) in texts.into_iter().enumerate().filter(|(_, text)| text.contains("\nreserve x for object;\n")) {
                            use mizar_artifact::comment_projection::*;
                            let commented = CommentedArtifact {
                                artifact: app.artifacts[index].clone(),
                                comments: doc7_projection(text, vec![doc7_landmark(
                                    "TheoremItem", text.find("theorem").unwrap(), text.len(), None,
                                    Some(&app.artifacts[index].exports[0]),
                                )]),
                            };
                            let entry = &mut app.manifest.modules[index];
                            let written = write_published_artifact(
                                &app.root, &PublishedArtifactPath::new(&entry.artifact_file).unwrap(),
                                &commented_artifact_json(&commented).unwrap(),
                                &artifact_hash_domain(COMMENTED_ARTIFACT_SCHEMA_FAMILY, COMMENTED_ARTIFACT_SCHEMA_VERSION),
                                &artifact_hash_excluded_paths(),
                            ).unwrap();
                            entry.artifact_hash.digest = written.artifact_hash;
                            entry.interface_hash.digest = commented.compute_interface_hash().unwrap();
                            entry.implementation_hash.digest = commented.compute_implementation_hash().unwrap();
                        }
                        app.hash = write_manifest_file(&app.root, &app.manifest).unwrap().artifact_hash;
                        let mut request = plans[0].request.clone();
                        request.expected_manifest_hash = app.hash;
                        request.output_dir = auxiliary(&app).output_root;
                        let plan = build_doc_plans(
                            &registry,
                            plans[0].build_request,
                            plans[0].snapshot,
                            &workspace,
                            &DocBuildRequest {
                                profile: plans[0].profile.clone(),
                                publications: vec![request],
                            },
                        )
                        .unwrap()
                        .remove(0);
                        let imports = authenticate_doc_imports(
                            &registry, &workspace, &plan, &[], &inputs(&app, &views[0]),
                        )
                        .unwrap();
                        assert_eq!(imports.closure_coverage(), DocImportCoverage::Complete);
                        let products = products(&app);
                        let identities = authenticate_doc_identities(
                            &registry, &workspace, &imports, &[],
                            &products.iter().collect::<Vec<_>>(),
                        )
                        .unwrap();
                        let direct = authenticate_doc_direct_by(&imports, &[]).unwrap();
                        let sources = authenticate_doc_sources(
                            &registry, &workspace, &imports, &[], &direct,
                        )
                        .unwrap();
                        let destinations =
                            allocate(&app, &imports, &identities, auxiliary(&app)).unwrap();
                        Self { app, registry, workspace, plan, imports, identities, sources, direct, destinations }
                    }

                    fn compose(
                        &self,
                        parsed: &[(&ParsedComments<'_, '_>, &[Vec<C>])],
                    ) -> Result<String, DocBuildError> {
                        canonical_auxiliary_json(
                            &self.registry, &self.workspace, &[], &self.imports,
                            (&self.identities, &self.sources, &self.direct), parsed,
                            (&self.destinations, SPEC),
                        )
                    }
                }

                fn field<'a>(value: &'a J, key: &str) -> &'a J {
                    let J::Object(fields) = value else { panic!("object") };
                    &fields[key]
                }

                fn rows(value: &J) -> &[J] {
                    let J::Array(rows) = value else { panic!("array") };
                    rows
                }

                fn wire(text: &str) -> J {
                    serde_json::from_str(text).unwrap()
                }

                #[test]
                fn doc13_auxiliary_mixed_encounters_keep_gaps_repeats_and_resolution() {
                    let f = Fixture::new([
                        "::: [shared]: Item0\n:::\n::: `ordinary` `Item0` [a][shared] [url](https://host) [b][shared] `Missing`\n:::\n::: @see exact.Item1\n:::\n::: @see\nreserve x for object;\n::: `Item0`\ntheorem T: thesis;",
                        "::: `exact.Item1`\ntheorem T: thesis;",
                    ], false);
                    let attached = f.app.artifacts.iter().map(|a| attach_comments(&f.plan, &a.module, None).unwrap()).collect::<Vec<_>>();
                    let parsed = attached.iter().map(|a| parse_comments(a, &[])).collect::<Vec<_>>();
                    let classes = [vec![vec![C::Ordinary, C::Label, C::Label, C::External, C::Label, C::Label, C::Fqn], vec![C::Label]], vec![vec![C::Fqn]]];
                    let pairs = [(&parsed[0], classes[0].as_slice()), (&parsed[1], classes[1].as_slice())];
                    let output = f.compose(&pairs).unwrap();
                    assert_eq!(output, f.compose(&[pairs[1], pairs[0]]).unwrap());
                    let value = wire(&output);
                    let refs = rows(field(&value, "references"));
                    assert_eq!(refs.len(), 7);
                    assert_eq!(field(&refs[5], "subject"), &serde_json::json!([
                        ["destination-allocation", "1.0.0-test", null, ["one"], "2026", f.app.hash.to_lower_hex()],
                        ["item", f.app.artifacts[0].exports[0].origin_id, "exact.Item0"],
                    ]));
                    assert_eq!(refs[..5].iter().map(|r| field(field(r, "provenance"), "occurrence")).collect::<Vec<_>>(), ["1", "2", "4", "5", "6"].iter().map(|s| J::String((*s).into())).collect::<Vec<_>>().iter().collect::<Vec<_>>());
                    assert_eq!(field(&refs[1], "reference"), field(&refs[2], "reference"));
                    assert_eq!(field(&refs[1], "form"), &J::String("explicit".into()));
                    assert_eq!(field(&refs[1], "reference"), &serde_json::json!(["Item0", "Item0"]));
                    assert_eq!(field(&refs[4], "reference"), &serde_json::json!(["exact.Item1", "exact.Item1"]));
                    assert_eq!(field(field(&refs[1], "provenance"), "logical_range"), field(field(&refs[2], "provenance"), "logical_range"));
                    assert_eq!(field(&refs[3], "state"), &J::String("unresolved".into()));
                    assert!(rows(field(&refs[3], "targets")).is_empty());
                    assert_eq!(field(&refs[4], "form"), &J::String("see".into()));
                    assert_eq!(field(&refs[0], "state"), &J::String("resolved".into()));
                    assert_eq!(field(&refs[4], "state"), &J::String("resolved".into()));
                    let target = serde_json::json!(["item", ["destination-allocation", "1.0.0-test", null, ["one"], "2026", f.app.artifacts[0].exports[0].origin_id, f.app.hash.to_lower_hex()]]);
                    let module = serde_json::json!(["destination-allocation", "1.0.0-test", null, ["one"], "2026", f.app.hash.to_lower_hex()]);
                    assert_eq!(field(&refs[0], "targets"), &serde_json::json!([target]));
                    assert_eq!(field(&refs[0], "destinations"), &serde_json::json!([[target, [["one", "index.html"], "exact.Item0"]]]));
                    assert_eq!(field(&refs[0], "routes"), &serde_json::json!([[target, "current", null, module]]));
                    let section = [vec![C::Section; 7]];
                    assert!(f.compose(&[(&parsed[0], &section), pairs[1]]).is_err());
                }

                #[test]
                fn doc13_auxiliary_required_products_and_forged_views_refuse_without_mutation() {
                    let f = Fixture::new(["::: `Item0` [link](Item0)\n:::\n::: @see Item1 body\ntheorem T: thesis;", "::: empty\ntheorem T: thesis;"], false);
                    let attached = f.app.artifacts.iter().map(|a| attach_comments(&f.plan, &a.module, None).unwrap()).collect::<Vec<_>>();
                    let parsed = attached.iter().map(|a| parse_comments(a, &[])).collect::<Vec<_>>();
                    let classes = [vec![vec![C::Label; 3]], vec![vec![]]];
                    let pairs = [(&parsed[0], classes[0].as_slice()), (&parsed[1], classes[1].as_slice())];
                    let before = format!("{:?}{:?}{:?}{:?}{:?}{:?}{:?}", f.plan, f.imports, f.identities, f.sources, f.direct, f.destinations, parsed);
                    assert!(f.compose(&pairs).is_ok());
                    assert!(f.compose(&pairs[..1]).is_err());
                    assert!(f.compose(&[pairs[0], pairs[0]]).is_err());
                    assert!(f.compose(&[(&parsed[0], &[vec![C::Label]]), pairs[1]]).is_err());
                    for mutation in 0..4 {
                        let mut forged = parse_comments(&attached[0], &[]);
                        match mutation {
                            0 => forged.blocks[0].events.clear(),
                            1 => forged.blocks[0].source_map[0].1.start += 1,
                            2 => forged.blocks[0].fields[0].body.clear(),
                            _ => forged.blocks[0].destinations.clear(),
                        }
                        assert!(f.compose(&[(&forged, &classes[0]), pairs[1]]).is_err(), "mutation {mutation}");
                    }
                    assert!(canonical_auxiliary_json(&f.registry, &f.workspace, &[], &f.imports, (&f.identities, &f.sources, &f.direct), &pairs, (&f.destinations, "foreign")).is_err());
                    for mutation in 0..4 {
                        let mut changed = f.plan.clone();
                        match mutation {
                            0 => changed.profile.include_private_docs = true,
                            1 => changed.request.output_dir.push("changed"),
                            2 => changed.request.expected_manifest_hash = mizar_session::hash_text("foreign"),
                            _ => changed.index.modules.values_mut().next().unwrap().comment_projection = AJ::Null,
                        }
                        let foreign = attach_comments(&changed, &f.app.artifacts[0].module, None).unwrap();
                        let foreign = parse_comments(&foreign, &[]);
                        assert!(f.compose(&[(&foreign, &classes[0]), pairs[1]]).is_err());
                    }
                    assert_eq!(before, format!("{:?}{:?}{:?}{:?}{:?}{:?}{:?}", f.plan, f.imports, f.identities, f.sources, f.direct, f.destinations, parsed));
                    let manifest_path = f.app.root.join("artifact-manifest.json");
                    let original_manifest = std::fs::read(&manifest_path).unwrap();
                    std::fs::write(&manifest_path, b"tampered").unwrap();
                    assert!(f.compose(&pairs).is_err());
                    std::fs::write(&manifest_path, original_manifest).unwrap();
                    assert!(f.compose(&pairs).is_ok());
                    let snapshot = f.registry.get(f.plan.snapshot).unwrap();
                    f.registry.create_snapshot(f.plan.build_request, SnapshotInput {
                        workspace_root: snapshot.workspace_root,
                        source_versions: snapshot.source_versions,
                        dependency_artifacts: snapshot.dependency_artifacts,
                        lockfile_hash: snapshot.lockfile_hash,
                        toolchain: snapshot.toolchain,
                        verifier_config_hash: mizar_session::hash_text("stale auxiliary"),
                    }).unwrap();
                    assert!(f.compose(&pairs).is_err());
                }

                #[test]
                fn doc13_auxiliary_empty_and_failed_conversion_never_fabricate_occurrences() {
                    for (body, unavailable) in [("", false), (":::\n", false), ("::: <script>raw</script>\n", false), ("::: `Item0\n::: continued`\n", false), (":::\n", true)] {
                        let text = format!("{body}theorem T: thesis;");
                        let f = Fixture::new([&text, "::: `Item1`\ntheorem T: thesis;"], unavailable);
                        let attached = f.app.artifacts.iter().map(|a| attach_comments(&f.plan, &a.module, None).unwrap()).collect::<Vec<_>>();
                        let parsed = attached.iter().map(|a| parse_comments(a, &[])).collect::<Vec<_>>();
                        let first = if body.contains('`') { vec![vec![C::Label]] } else { parsed[0].blocks.iter().map(|_| vec![]).collect() };
                        let second = if unavailable { vec![] } else { vec![vec![C::Label]] };
                        let output = f.compose(&[(&parsed[0], &first), (&parsed[1], &second)]).unwrap();
                        let value = wire(&output);
                        let refs = rows(field(&value, "references"));
                        assert_eq!(parsed[0].available(), !unavailable);
                        assert_eq!(refs.len(), if unavailable { 0 } else if body.contains('`') { 2 } else { 1 });
                        for reference in refs {
                            let provenance = field(reference, "provenance");
                            assert_eq!(field(provenance, "mapping"), &J::String("complete".into()));
                            assert!(!rows(field(provenance, "segments")).is_empty());
                        }
                        assert_eq!(field(field(&value, "coverage"), "citation_state"), &J::String("unavailable".into()));
                        if body.contains('`') {
                            assert_eq!(rows(field(field(&refs[0], "provenance"), "segments")).len(), 2);
                            for missing in [false, true] {
                                let mut degraded = parse_comments(&attached[0], &[]);
                                if missing {
                                    degraded.blocks[0].source_map.clear();
                                } else {
                                    degraded.blocks[0].source_map.pop();
                                }
                                let output = f.compose(&[(&degraded, &first), (&parsed[1], &[vec![C::Label]])]).unwrap();
                                let value = wire(&output);
                                let degraded_refs = rows(field(&value, "references"));
                                assert_eq!(degraded_refs.len(), 2);
                                let provenance = field(&degraded_refs[0], "provenance");
                                assert_eq!(field(provenance, "mapping"), &J::String(if missing { "unavailable" } else { "incomplete" }.into()));
                                assert_eq!(rows(field(provenance, "segments")).len(), usize::from(!missing));
                            }
                            let mut faulty_attachment = attach_comments(&f.plan, &f.app.artifacts[0].module, None).unwrap();
                            let mut faulty_row = faulty_attachment.blocks[0].lines[0].clone();
                            let AJ::Array(fields) = &mut faulty_row else { panic!("line") };
                            fields[1] = doc7_range(1, 1);
                            faulty_attachment.blocks[0].lines[0] = &faulty_row;
                            let failed = parse_comments(&faulty_attachment, &[]);
                            assert!(failed.blocks[0].fallback);
                            let output = f.compose(&[(&failed, &[vec![]]), (&parsed[1], &[vec![C::Label]])]).unwrap();
                            assert_eq!(rows(field(&wire(&output), "references")).len(), 1);
                        }
                    }
                }

                #[test]
                fn doc13_auxiliary_citation_coverage_empty_unmapped_and_repeated_edges() {
                    let mut f = Fixture::new(["::: module\ntheorem T: thesis by T, T;", "::: module\ntheorem T: thesis;"], false);
                    let attached = f.app.artifacts.iter().map(|a| attach_comments(&f.plan, &a.module, None).unwrap()).collect::<Vec<_>>();
                    let parsed = attached.iter().map(|a| parse_comments(a, &[])).collect::<Vec<_>>();
                    let pairs = [(&parsed[0], &[vec![]][..]), (&parsed[1], &[vec![]][..])];
                    let endpoint = DirectByTarget::Theorem(Box::new(theorem_endpoint(&f.app, 0)));
                    let complete = citation_projection(&f.app, 0, vec![endpoint.clone(), endpoint]);
                    let empty = citation_projection(&f.app, 1, vec![]);
                    let unmapped = citation_projection(&f.app, 0, vec![DirectByTarget::Unmapped; 2]);
                    for (projections, state, count) in [
                        (vec![], "unavailable", 0),
                        (vec![&complete], "incomplete", 2),
                        (vec![&empty, &complete], "complete", 2),
                        (vec![&unmapped, &empty], "incomplete", 2),
                    ] {
                        f.direct = authenticate_doc_direct_by(&f.imports, &projections).unwrap();
                        f.sources = authenticate_doc_sources(&f.registry, &f.workspace, &f.imports, &[], &f.direct).unwrap();
                        let output = f.compose(&pairs).unwrap();
                        let value = wire(&output);
                        let coverage = field(&value, "coverage");
                        assert_eq!(field(coverage, "closure_state"), &J::String("complete".into()));
                        assert_eq!(field(coverage, "citation_state"), &J::String(state.into()));
                        let citations = rows(field(&value, "citations"));
                        assert_eq!(citations.len(), count);
                        if count != 0 {
                            assert_eq!(field(&citations[0], "target_ordinal"), &J::String("0".into()));
                            assert_eq!(field(&citations[1], "target_ordinal"), &J::String("1".into()));
                        }
                        let used = rows(field(&value, "used_by"));
                        assert_eq!(used.len(), 2);
                        assert!(used.iter().all(|row| field(row, "state") == &J::String(state.into())));
                        if state == "complete" {
                            assert_eq!(rows(field(&used[0], "citing")).len(), 1);
                            assert!(rows(field(&used[1], "citing")).is_empty());
                            assert_eq!(rows(field(coverage, "examined")).len(), 2);
                        } else if state == "incomplete" && rows(field(&used[0], "citing")).is_empty() {
                            assert!(citations.iter().all(|row| field(row, "cited") == &J::Null));
                        }
                    }
                    let absent_citing = project_frontend_direct_by(
                        &f.app.frontend[0], &f.app.artifacts[0], f.app.hash,
                        |_| None, |_, _| DirectByTarget::Unmapped,
                    ).unwrap();
                    f.direct = authenticate_doc_direct_by(&f.imports, &[&absent_citing, &empty]).unwrap();
                    f.sources = authenticate_doc_sources(&f.registry, &f.workspace, &f.imports, &[], &f.direct).unwrap();
                    assert!(f.compose(&pairs).is_err());
                    let producers = f.app.artifacts.iter().map(|artifact| (
                        artifact.module.clone(), f.app.hash,
                        f.imports.producer(&artifact.module, f.app.hash).unwrap(),
                    )).collect::<Vec<_>>();
                    let products = products(&f.app);
                    for (count, state) in [(0, "unavailable"), (1, "incomplete")] {
                        let imports = authenticate_doc_imports(&f.registry, &f.workspace, &f.plan, &[], &producers[..count]).unwrap();
                        let identities = authenticate_doc_identities(&f.registry, &f.workspace, &imports, &[], &products.iter().collect::<Vec<_>>()).unwrap();
                        let direct = authenticate_doc_direct_by(&imports, &[&complete, &empty]).unwrap();
                        let sources = authenticate_doc_sources(&f.registry, &f.workspace, &imports, &[], &direct).unwrap();
                        let destinations = allocate(&f.app, &imports, &identities, auxiliary(&f.app)).unwrap();
                        let output = canonical_auxiliary_json(&f.registry, &f.workspace, &[], &imports, (&identities, &sources, &direct), &pairs, (&destinations, SPEC)).unwrap();
                        let value = wire(&output);
                        let coverage = field(&value, "coverage");
                        assert_eq!(field(coverage, "closure_state"), &J::String(state.into()));
                        assert_eq!(field(coverage, "citation_state"), &J::String("complete".into()));
                        assert!(rows(field(&value, "used_by")).iter().all(|row| field(row, "state") == &J::String(state.into())));
                    }
                }

                #[test]
                fn doc13_auxiliary_full_closure_excludes_dependency_subjects_and_is_order_stable() {
                    let mut app = theorem_publication("aux-app", [
                        "::: `T`\nimport aux_dep.module_0 as D; import aux_dep.module_1 as E; theorem T: thesis by T, T, D;",
                        "::: module\ntheorem T: thesis;",
                    ]);
                    let mut dep = theorem_publication("aux_dep", [
                        "::: `T`\ntheorem T: thesis proof thus thesis by T; end;", "::: module\ntheorem T: thesis;",
                    ]);
                    for publication in [&mut app, &mut dep] {
                        publication.artifacts[1].proof_witnesses = publication.artifacts[0].proof_witnesses.clone();
                        publication.artifacts[1].obligations = publication.artifacts[0].obligations.clone();
                        publication.manifest.modules[1].proof_witnesses = publication.manifest.modules[0].proof_witnesses.clone();
                        for (artifact, summary) in publication.artifacts.iter().zip(&mut publication.summaries) {
                            let export = &artifact.exports[0];
                            summary.exported_labels = vec![mizar_artifact::module_summary::ExportedLabelSummary {
                                origin_id: export.origin_id.clone(), label: "T".into(),
                                owner_fully_qualified_name: export.fully_qualified_name.clone(),
                                visibility: "public".into(), source_range: export.source_range,
                                target_kind: "theorem".into(),
                            }];
                            summary.refresh_interface_hash().unwrap();
                        }
                    }
                    app.summaries[0].exported_labels[0].label = "Local".into();
                    for (index, (artifact, summary)) in app.artifacts.iter_mut().zip(&mut app.summaries).enumerate() {
                        artifact.module.module_path = format!("app_{index}");
                        let source_file = format!("src/app_{index}.miz");
                        std::fs::rename(app.root.join(&artifact.source_file), app.root.join(&source_file)).unwrap();
                        artifact.source_file = source_file;
                        artifact.exports[0].fully_qualified_name = format!("aux-app::app_{index}::T");
                        summary.module = artifact.module.clone();
                        summary.exported_labels[0].owner_fully_qualified_name = artifact.exports[0].fully_qualified_name.clone();
                        summary.refresh_interface_hash().unwrap();
                    }
                    for publication in [&mut app, &mut dep] {
                        for (artifact, summary) in publication.artifacts.iter().zip(&mut publication.summaries) {
                            summary.exported_symbols = artifact.exports.iter().map(|export| {
                                mizar_artifact::module_summary::ExportedSymbolSummary {
                                    origin_id: export.origin_id.clone(),
                                    fully_qualified_name: export.fully_qualified_name.clone(),
                                    namespace_path: vec![],
                                    visibility: "public".into(),
                                    declaration_kind: export.export_kind.clone(),
                                    source_range: export.source_range,
                                    rendered_signature: export.rendered_signature.clone(),
                                    interface_fingerprint: export.interface_fingerprint.digest,
                                    proof_status: None,
                                }
                            }).collect();
                            summary.refresh_interface_hash().unwrap();
                        }
                    }
                    let (registry, workspace, plans, views) = context(&mut [&mut app, &mut dep]);
                    let mut request = plans[0].request.clone();
                    request.output_dir = auxiliary(&app).output_root;
                    let plans = build_doc_plans(&registry, plans[0].build_request, plans[0].snapshot, &workspace, &DocBuildRequest { profile: plans[0].profile.clone(), publications: vec![request] }).unwrap();
                    let inventory = [(&dep.manifest.package, dep.hash, dep.root.as_path())];
                    let producers = inputs(&app, &views[0]).into_iter().chain(inputs(&dep, &views[1])).collect::<Vec<_>>();
                    let imports = authenticate_doc_imports(&registry, &workspace, &plans[0], &inventory, &producers).unwrap();
                    assert_eq!(imports.closure_coverage(), DocImportCoverage::Complete);
                    let products = products(&app).into_iter().chain(products(&dep)).collect::<Vec<_>>();
                    let identities = authenticate_doc_identities(&registry, &workspace, &imports, &inventory, &products.iter().rev().collect::<Vec<_>>()).unwrap();
                    let own = DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0)));
                    let external = DirectByTarget::Theorem(Box::new(theorem_endpoint(&dep, 0)));
                    let projections = [
                        citation_projection(&app, 0, vec![own.clone(), own, external.clone()]),
                        citation_projection(&app, 1, vec![]),
                        citation_projection(&dep, 0, vec![external]),
                        citation_projection(&dep, 1, vec![]),
                    ];
                    let attached = app.artifacts.iter().map(|a| attach_comments(&plans[0], &a.module, None).unwrap()).collect::<Vec<_>>();
                    let parsed = attached.iter().map(|a| parse_comments(a, &[])).collect::<Vec<_>>();
                    let classes = [vec![vec![C::Label]], vec![vec![]]];
                    let destinations = allocate_doc_destinations(&imports, &identities, &app.root.join("site"), SPEC, auxiliary(&app)).unwrap();
                    let mut outputs = Vec::new();
                    for reverse in [false, true] {
                        let direct = authenticate_doc_direct_by(&imports, &if reverse { projections.iter().rev().collect::<Vec<_>>() } else { projections.iter().collect() }).unwrap();
                        let sources = authenticate_doc_sources(&registry, &workspace, &imports, &inventory, &direct).unwrap();
                        let pairs = if reverse { [(&parsed[1], classes[1].as_slice()), (&parsed[0], classes[0].as_slice())] } else { [(&parsed[0], classes[0].as_slice()), (&parsed[1], classes[1].as_slice())] };
                        outputs.push(canonical_auxiliary_json(&registry, &workspace, &inventory, &imports, (&identities, &sources, &direct), &pairs, (&destinations, SPEC)).unwrap());
                    }
                    assert_eq!(outputs[0], outputs[1]);
                    let value = wire(&outputs[0]);
                    let endpoint = |publication: &Publication, index: usize| serde_json::json!([
                        publication.manifest.package.package_id, "1.0.0-test", null,
                        [publication.artifacts[index].module.module_path], "2026",
                        publication.artifacts[index].exports[0].origin_id, publication.hash.to_lower_hex(),
                    ]);
                    let a0 = endpoint(&app, 0);
                    let a1 = endpoint(&app, 1);
                    let d0 = endpoint(&dep, 0);
                    let d1 = endpoint(&dep, 1);
                    let module = |item: &J| { let mut value = item.clone(); value.as_array_mut().unwrap().remove(5); value };
                    let references = rows(field(&value, "references"));
                    assert_eq!(references.len(), 1);
                    assert_eq!(field(&references[0], "state"), &J::String("ambiguous".into()));
                    let targets = serde_json::json!([["item", d0], ["item", d1]]);
                    assert_eq!(field(&references[0], "targets"), &targets);
                    assert_eq!(field(&references[0], "routes"), &serde_json::json!([
                        [["item", d0], "import", "0", module(&d0)],
                        [["item", d1], "import", "1", module(&d1)],
                    ]));
                    assert_eq!(field(&references[0], "destinations"), &serde_json::json!([
                        [["item", d0], [["module_0", "index.html"], "aux_dep::module_0::T"]],
                        [["item", d1], [["module_1", "index.html"], "aux_dep::module_1::T"]],
                    ]));
                    let citations = rows(field(&value, "citations"));
                    assert_eq!(citations.iter().map(|row| serde_json::json!([field(row, "citing"), field(row, "cited"), field(row, "by_ordinal"), field(row, "target_ordinal")])).collect::<Vec<_>>(), vec![
                        serde_json::json!([a0, a0, "0", "0"]),
                        serde_json::json!([a0, a0, "0", "1"]),
                        serde_json::json!([a0, d0, "0", "2"]),
                        serde_json::json!([d0, d0, "0", "0"]),
                    ]);
                    assert_eq!(field(&value, "used_by"), &serde_json::json!([
                        {"target": a0, "state": "complete", "citing": [a0]},
                        {"target": a1, "state": "complete", "citing": []},
                    ]));
                    let coverage = field(&value, "coverage");
                    assert_eq!(field(coverage, "closure"), &serde_json::json!([module(&a0), module(&a1), module(&d0), module(&d1)]));
                    assert_eq!(field(coverage, "examined"), &serde_json::json!([[a0, ["body"]], [a1, ["body"]], [d0, ["body", "proof"]], [d1, ["body"]]]));
                    assert_eq!(field(coverage, "citation_state"), &J::String("complete".into()));
                    for subject in rows(field(&value, "references")).iter().map(|r| field(r, "subject")) {
                        assert!(!format!("{subject:?}").contains("aux_dep"));
                    }
                }

                #[test]
                fn doc13_auxiliary_golden_canonical_identity_nulls_offsets_and_utf8() {
                    let text = "::: `é/\u{1}`\ntheorem T: thesis by T;";
                    let mut f = Fixture::new([text, "::: empty\ntheorem T: thesis;"], false);
                    let projection = citation_projection(&f.app, 0, vec![DirectByTarget::Theorem(Box::new(theorem_endpoint(&f.app, 0)))]);
                    let empty = citation_projection(&f.app, 1, vec![]);
                    f.direct = authenticate_doc_direct_by(&f.imports, &[&projection, &empty]).unwrap();
                    f.sources = authenticate_doc_sources(&f.registry, &f.workspace, &f.imports, &[], &f.direct).unwrap();
                    let attached = f.app.artifacts.iter().map(|a| attach_comments(&f.plan, &a.module, None).unwrap()).collect::<Vec<_>>();
                    let parsed = attached.iter().map(|a| parse_comments(a, &[])).collect::<Vec<_>>();
                    let pairs = [(&parsed[0], &[vec![C::Unavailable]][..]), (&parsed[1], &[vec![]][..])];
                    let hash = f.app.hash.to_lower_hex();
                    let source_hash = f.app.artifacts[0].source_hash.to_lower_hex();
                    let one = format!("[\"destination-allocation\",\"1.0.0-test\",null,[\"one\"],\"2026\",\"{hash}\"]");
                    let two = format!("[\"destination-allocation\",\"1.0.0-test\",null,[\"two\"],\"2026\",\"{hash}\"]");
                    let item = |index: usize, path: &str| format!("[\"destination-allocation\",\"1.0.0-test\",null,[\"{path}\"],\"2026\",\"{}\",\"{hash}\"]", f.app.artifacts[index].exports[0].origin_id);
                    let cited_start = text.find("by T").unwrap() + 3;
                    let expected = format!(concat!(
                        "{{\"format_version\":1,\"package_version\":\"1.0.0-test\",\"references\":[",
                        "{{\"subject\":[{},[\"module\"]],\"form\":\"code\",\"reference\":[\"`é/\\u0001`\",\"é/\\u0001\"],",
                        "\"state\":\"unresolved\",\"targets\":[],\"routes\":[],\"destinations\":[],",
                        "\"provenance\":{{\"block\":\"0\",\"occurrence\":\"0\",\"logical_range\":[\"0\",\"6\"],\"mapping\":\"complete\",",
                        "\"segments\":[[[{},\"src/one.miz\",\"{}\"],\"4\",\"10\"]]}}}}],",
                        "\"citations\":[{{\"citing\":{},\"cited\":{},\"by_ordinal\":\"0\",\"target_ordinal\":\"0\",",
                        "\"provenance\":{{\"mapping\":\"complete\",\"segments\":[[[{},\"src/one.miz\",\"{}\"],\"{}\",\"{}\"]]}}}}],",
                        "\"used_by\":[{{\"target\":{},\"state\":\"complete\",\"citing\":[{}]}},",
                        "{{\"target\":{},\"state\":\"complete\",\"citing\":[]}}],",
                        "\"coverage\":{{\"closure_state\":\"complete\",\"closure\":[{},{}],\"citation_state\":\"complete\",\"examined\":[[{},[\"body\"]],[{},[\"body\"]]]}}}}\n"
                    ), one, one, source_hash, item(0, "one"), item(0, "one"), one, source_hash,
                        cited_start, cited_start + 1, item(0, "one"), item(0, "one"), item(1, "two"),
                        one, two, item(0, "one"), item(1, "two"));
                    for _ in 0..2 {
                        assert_eq!(f.compose(&pairs).unwrap(), expected);
                    }
                }
            }

            #[test]
            fn doc13_destination_q1_spelling_preserves_exact_stored_components() {
                for (label, encoded) in [
                    ("Simple_2-3.4", "Simple_2-3.4"),
                    ("é%#~", "~c3~a9~25~23~7e"),
                    (".", "~2e"),
                    ("..", "~2e~2e"),
                    ("last.", "last~2e"),
                ] {
                    let mut app = fixture([&["one"], &["nested", "leaf"]]);
                    let version = "2.3.4+stored".to_string();
                    app.manifest.package.package_version = Some(version.clone());
                    for (artifact, summary) in app.artifacts.iter_mut().zip(&mut app.summaries) {
                        artifact.module.package_version = Some(version.clone());
                        summary.module = artifact.module.clone();
                    }
                    app.summaries[0].exported_labels[0].label = label.into();
                    let (inputs, identities) = authenticated(&mut app);
                    let mut table = auxiliary(&app);
                    let version_encoded = "2.3.4~2bstored";
                    table.output_root = app.root.join("site").join(format!("v{version_encoded}"));
                    let result = allocate(&app, &inputs, &identities, table.clone()).unwrap();
                    assert_eq!(result.allocations().output_root(), table.output_root);
                    assert_eq!(
                        result
                            .allocations()
                            .module_page(&app.artifacts[0].module, app.hash),
                        Some("one/index.html")
                    );
                    assert_eq!(
                        result
                            .allocations()
                            .module_page(&app.artifacts[1].module, app.hash),
                        Some("nested/leaf.html")
                    );
                    let dedicated = result
                        .dedicated_item(
                            &app.artifacts[0].module,
                            app.hash,
                            &app.artifacts[0].exports[0],
                        )
                        .unwrap();
                    assert_eq!(dedicated.0, format!("one/items/{encoded}.html"));
                    assert_eq!(dedicated.1, "exact.Item0");
                    assert_eq!(
                        encode_doc_href(dedicated.0, Some(dedicated.1)),
                        format!("one/items/{encoded}.html#exact.Item0")
                    );
                }
                let mut app = fixture([&["one"], &["two"]]);
                app.summaries[0].exported_labels[0].label.clear();
                assert!(module_summary_json(&app.summaries[0]).is_err());
            }

            #[test]
            fn doc13_destination_exact_complete_inventory_and_auxiliary_binding() {
                let mut app = fixture([&["one"], &["two"]]);
                app.artifacts[1].exports.clear();
                app.summaries[1].exported_labels.clear();
                let (inputs, identities) = authenticated(&mut app);
                let table = auxiliary(&app);
                let result = allocate(&app, &inputs, &identities, table.clone()).unwrap();
                assert_eq!(
                    result
                        .allocations()
                        .module_page(&app.artifacts[1].module, app.hash),
                    Some("two/index.html")
                );
                for coverage in [
                    DocImportCoverage::Incomplete,
                    DocImportCoverage::Unavailable,
                ] {
                    let mut invalid = table.clone();
                    invalid.coverage = coverage;
                    assert!(allocate(&app, &inputs, &identities, invalid).is_err());
                }
                let mut wrong_root = table.clone();
                wrong_root.output_root.push("wrong");
                assert!(allocate(&app, &inputs, &identities, wrong_root).is_err());
                for mutation in 0..5 {
                    let mut other = fixture([&["one"], &["two"]]);
                    match mutation {
                        0 => {
                            other.manifest.package.package_id.push_str("-foreign");
                            for (artifact, summary) in
                                other.artifacts.iter_mut().zip(&mut other.summaries)
                            {
                                artifact.module.package_id =
                                    other.manifest.package.package_id.clone();
                                summary.module = artifact.module.clone();
                            }
                        }
                        1 => other.artifacts[0].exports.clear(),
                        2 => other.artifacts[0].exports[0]
                            .origin_id
                            .push_str("-different"),
                        3 => other.artifacts[0].exports[0]
                            .rendered_signature
                            .push_str(" changed"),
                        _ => {
                            other.artifacts.pop();
                            other.summaries.pop();
                            other.manifest.modules.pop();
                        }
                    }
                    other.summaries[0].module = other.artifacts[0].module.clone();
                    let (_, mismatched) = authenticated(&mut other);
                    assert!(
                        allocate(&app, &inputs, &mismatched, table.clone()).is_err(),
                        "inventory mutation {mutation}"
                    );
                }
                for coverage in [
                    DocImportCoverage::Complete,
                    DocImportCoverage::Incomplete,
                    DocImportCoverage::Unavailable,
                ] {
                    let mut supplied = table.clone();
                    supplied.pages.push(page("spec.html"));
                    supplied.pages[0].section_ids.push("section-id".into());
                    supplied.sections = Some(DocSectionIndex {
                        version: SPEC.into(),
                        coverage,
                        sections: vec![DocSectionAllocation {
                            id: "§1".into(),
                            path: "spec.html".into(),
                            fragment: "section-id".into(),
                        }],
                    });
                    let result = allocate(&app, &inputs, &identities, supplied.clone()).unwrap();
                    assert_eq!(result.allocations().section_coverage(), coverage);
                    supplied
                        .sections
                        .as_mut()
                        .unwrap()
                        .version
                        .push_str("-foreign");
                    assert!(allocate(&app, &inputs, &identities, supplied).is_err());
                }
            }

            #[test]
            fn doc13_destination_paired_bindings_and_whole_product_refusals() {
                use mizar_doc::{comments::attach_comments, links::*, markdown::parse_comments};
                let mut app = fixture([&["one"], &["two"]]);
                let text = "::: Item0\n";
                std::fs::write(app.root.join(&app.artifacts[0].source_file), text).unwrap();
                app.artifacts[0].source_hash = mizar_session::hash_text(text);
                app.summaries[0].source_hash = app.artifacts[0].source_hash;
                app.summaries[0].refresh_interface_hash().unwrap();
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let mut request = plans[0].request.clone();
                request.output_dir = auxiliary(&app).output_root;
                let plans = build_doc_plans(
                    &registry,
                    plans[0].build_request,
                    plans[0].snapshot,
                    &workspace,
                    &DocBuildRequest {
                        profile: plans[0].profile.clone(),
                        publications: vec![request],
                    },
                )
                .unwrap();
                let inputs = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let products = products(&app);
                let identities = authenticate_doc_identities(
                    &registry,
                    &workspace,
                    &inputs,
                    &[],
                    &products.iter().collect::<Vec<_>>(),
                )
                .unwrap();
                let result = allocate(&app, &inputs, &identities, auxiliary(&app)).unwrap();
                let reversed = products.iter().rev().collect::<Vec<_>>();
                let reordered =
                    authenticate_doc_identities(&registry, &workspace, &inputs, &[], &reversed)
                        .unwrap();
                assert_eq!(
                    result,
                    allocate(&app, &inputs, &reordered, auxiliary(&app)).unwrap()
                );
                let attachments = attach_comments(
                    &plans[0],
                    &app.artifacts[0].module,
                    None,
                )
                .unwrap();
                let parsed = parse_comments(&attachments, &[]);
                let start = parsed.blocks[0].text.find("Item0").unwrap();
                let occurrence = ClassifiedDocOccurrence {
                    block: 0,
                    range: start..start + 5,
                    destination_ranges: std::iter::once(start..start + 5).collect(),
                    form: DocReferenceForm::Explicit,
                    interpreted: Some("Item0".into()),
                    classification: DocReferenceClassification::Label,
                };
                let direct_by = authenticate_doc_direct_by(&inputs, &[]).unwrap();
                let resolved = resolve_doc_links(
                    &parsed,
                    &inputs,
                    &direct_by,
                    result.allocations(),
                    SPEC,
                    &[occurrence],
                )
                .unwrap();
                assert!(
                    matches!(&resolved.references[0].outcome, DocLinkOutcome::Linked { href } if href == "one/index.html#exact.Item0")
                );
                for (index, artifact) in app.artifacts.iter().enumerate() {
                    let label = format!("Item{index}");
                    let fqn = format!("exact.Item{index}");
                    let module_path = format!("{}/index.html", artifact.module.module_path);
                    let dedicated_path =
                        format!("{}/items/{label}.html", artifact.module.module_path);
                    assert_eq!(
                        result
                            .allocations()
                            .item(&artifact.module, app.hash, &artifact.exports[0]),
                        Some((module_path.as_str(), fqn.as_str(), Some(label.as_str())))
                    );
                    assert_eq!(
                        result.dedicated_item(&artifact.module, app.hash, &artifact.exports[0]),
                        Some((dedicated_path.as_str(), fqn.as_str(), Some(label.as_str())))
                    );
                }
                for mutation in 0..3 {
                    let mut app = fixture([&["one"], &["two"]]);
                    match mutation {
                        0 => app.summaries[0].exported_labels.clear(),
                        1 => {
                            let mut ambiguous = app.summaries[0].exported_labels[0].clone();
                            ambiguous.origin_id.push_str("-other");
                            ambiguous.label.push_str("-other");
                            app.summaries[0].exported_labels.push(ambiguous);
                        }
                        2 => {
                            let mut duplicate = app.artifacts[0].exports[0].clone();
                            duplicate.origin_id.push_str("-other");
                            let mut label = app.summaries[0].exported_labels[0].clone();
                            label.origin_id.push_str("-other");
                            label.label.push_str("Other");
                            label.owner_fully_qualified_name =
                                duplicate.fully_qualified_name.clone();
                            app.artifacts[0].exports.push(duplicate);
                            app.summaries[0].exported_labels.push(label);
                        }
                        _ => unreachable!(),
                    }
                    let (inputs, identities) = authenticated(&mut app);
                    assert!(
                        allocate(&app, &inputs, &identities, auxiliary(&app)).is_err(),
                        "binding mutation {mutation}"
                    );
                }
                let mut duplicate_origin = app.artifacts[0].clone();
                let mut other_export = duplicate_origin.exports[0].clone();
                other_export.fully_qualified_name.push_str("Other");
                duplicate_origin.exports.push(other_export);
                assert!(
                    mizar_artifact::verified_artifact::verified_artifact_json(&duplicate_origin)
                        .is_err()
                );
                // A full id is never exposed as an optional alias on either paired page.
                let mut app = fixture([&["one"], &["two"]]);
                app.summaries[0].exported_labels[0].label = "exact.Item0".into();
                let (inputs, identities) = authenticated(&mut app);
                let result = allocate(&app, &inputs, &identities, auxiliary(&app)).unwrap();
                assert_eq!(
                    result
                        .allocations()
                        .item(
                            &app.artifacts[0].module,
                            app.hash,
                            &app.artifacts[0].exports[0]
                        )
                        .unwrap()
                        .2,
                    None
                );
                assert_eq!(
                    result
                        .dedicated_item(
                            &app.artifacts[0].module,
                            app.hash,
                            &app.artifacts[0].exports[0]
                        )
                        .unwrap()
                        .2,
                    None
                );
            }

            #[test]
            fn doc13_destination_reserved_slots_and_directory_conflicts() {
                let mut app = fixture([&["one"], &["nested", "leaf"]]);
                let (inputs, identities) = authenticated(&mut app);
                for path in [
                    "index.html",
                    "search.json",
                    "cross-references.json",
                    "assets",
                    "assets/site.css",
                    "one/index.html",
                    "one/items/Item0.html",
                    "one",
                    "nested",
                    "nested/leaf.html/child.html",
                    "search.json/child.html",
                ] {
                    let mut table = auxiliary(&app);
                    table.pages.push(page(path));
                    assert!(
                        allocate(&app, &inputs, &identities, table).is_err(),
                        "path {path}"
                    );
                }
                for paths in [
                    ["extra.html", "extra.html"],
                    ["extra", "extra/child.html"],
                    ["extra/child.html", "extra"],
                ] {
                    let mut table = auxiliary(&app);
                    table.pages.extend(paths.map(page));
                    assert!(
                        allocate(&app, &inputs, &identities, table).is_err(),
                        "paths {paths:?}"
                    );
                }
                let mut impersonation = auxiliary(&app);
                let mut forged = page("unused.html");
                forged.module = Some((app.artifacts[0].module.clone(), app.hash));
                impersonation.pages.push(forged);
                assert!(allocate(&app, &inputs, &identities, impersonation).is_err());
                let mut unbound_item = auxiliary(&app);
                let mut item_page = page("unbound.html");
                item_page.items.push(DocItemAllocation {
                    export: app.artifacts[0].exports[0].clone(),
                    label: None,
                    alias: None,
                });
                unbound_item.pages.push(item_page);
                assert!(allocate(&app, &inputs, &identities, unbound_item).is_err());
                for paths in [
                    [&["algebra"][..], &["algebra", "index"][..]],
                    [&["assets"][..], &["two"][..]],
                ] {
                    let mut app = fixture(paths);
                    let (inputs, identities) = authenticated(&mut app);
                    assert!(
                        allocate(&app, &inputs, &identities, auxiliary(&app)).is_err(),
                        "modules {paths:?}"
                    );
                }
            }

            #[test]
            fn doc13_destination_ascii_namespace_and_deterministic_permutations() {
                for paths in [
                    [&["Foo", "a"][..], &["foo", "b"][..]],
                    [&["Foo"][..], &["foo"][..]],
                ] {
                    let mut app = fixture(paths);
                    let (inputs, identities) = authenticated(&mut app);
                    assert!(allocate(&app, &inputs, &identities, auxiliary(&app)).is_err());
                }
                let mut app = fixture([&["one"], &["two"]]);
                let (inputs, identities) = authenticated(&mut app);
                for paths in [
                    ["ONE/index.html", "other.html"],
                    ["one/ITEMS/Other.html", "other.html"],
                    ["Foo/a.html", "foo/b.html"],
                    ["Foo.html", "foo.HTML"],
                    ["Foo", "foo/a.html"],
                    ["ASSETS/x.css", "other.html"],
                    ["INDEX.HTML", "other.html"],
                ] {
                    let mut table = auxiliary(&app);
                    table.pages.extend(paths.map(page));
                    assert!(
                        allocate(&app, &inputs, &identities, table).is_err(),
                        "paths {paths:?}"
                    );
                }
                let mut table = auxiliary(&app);
                table.pages.extend(["É/a.html", "é/b.html"].map(page));
                let forward = allocate(&app, &inputs, &identities, table.clone()).unwrap();
                table.pages.reverse();
                assert_eq!(
                    forward,
                    allocate(&app, &inputs, &identities, table).unwrap()
                );
                let mut app = fixture([&["one"], &["two"]]);
                let mut duplicate = app.artifacts[0].exports[0].clone();
                duplicate.origin_id.push_str("-other");
                duplicate.fully_qualified_name.push_str("Other");
                let mut label = app.summaries[0].exported_labels[0].clone();
                label.origin_id.push_str("-other");
                label.owner_fully_qualified_name = duplicate.fully_qualified_name.clone();
                app.artifacts[0].exports.push(duplicate);
                app.summaries[0].exported_labels.push(label);
                let (inputs, identities) = authenticated(&mut app);
                assert!(allocate(&app, &inputs, &identities, auxiliary(&app)).is_err());
            }
        }

        mod source_views {
            use super::*;
            use mizar_doc::{allocations::*, render::DocSourceViews};
            use mizar_session::TextRange;

            const SPEC: &str = "source-view-spec";

            fn fixture(texts: [&str; 2]) -> Publication {
                let mut app = destinations::fixture([&["one"], &["nested", "two"]]);
                // Capture genuine frontend identities before replacing their original text.
                let _ = context(&mut [&mut app]);
                for (index, original) in texts.into_iter().enumerate() {
                    let artifact = &mut app.artifacts[index];
                    std::fs::write(app.root.join(&artifact.source_file), original).unwrap();
                    let (loaded, _) = mizar_session::normalize_source_text(original);
                    artifact.source_hash = mizar_session::hash_text(&loaded);
                    artifact.exports[0].source_range.start_byte = 0;
                    artifact.exports[0].source_range.end_byte = loaded.len() as u64;
                    app.summaries[index].source_hash = artifact.source_hash;
                    app.summaries[index].exported_labels[0].source_range =
                        artifact.exports[0].source_range;
                    app.summaries[index].refresh_interface_hash().unwrap();
                }
                app
            }

            fn authenticated(
                app: &mut Publication,
            ) -> (
                AuthenticatedDocImports,
                AuthenticatedDocIdentities,
                AuthenticatedDocSources,
            ) {
                let (registry, workspace, plans, views) = context(&mut [&mut *app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(app, &views[0]),
                )
                .unwrap();
                let products = products(app);
                let identities = authenticate_doc_identities(
                    &registry,
                    &workspace,
                    &imports,
                    &[],
                    &products.iter().collect::<Vec<_>>(),
                )
                .unwrap();
                let direct = authenticate_doc_direct_by(&imports, &[]).unwrap();
                let sources =
                    authenticate_doc_sources(&registry, &workspace, &imports, &[], &direct)
                        .unwrap();
                (imports, identities, sources)
            }

            #[test]
            fn doc13_source_template_preserves_authenticated_bytes_and_refusals() {
                for (original, eof, expected) in [
                    (
                        "::: source\n",
                        false,
                        "<p class=\"mizar-source\">Source: <a href=\"../../sources/src/one.miz.html#L1\">line 1</a></p>\n",
                    ),
                    (
                        "\u{feff}::: α\r\n::: β\r\n",
                        false,
                        "<p class=\"mizar-source\">Source: <a href=\"../../sources/src/one.miz.html#L1\">line 1</a>; <a href=\"../../sources/src/one.miz.html#L1\">line 1</a>; <a href=\"../../sources/src/one.miz.html#L2\">line 2</a>; <a href=\"../../sources/src/one.miz.html#L2\">line 2</a></p>\n",
                    ),
                    (
                        "::: α\r\n",
                        true,
                        "<p class=\"mizar-source\">Source: <a href=\"../../sources/src/one.miz.html#L2\">line 2</a></p>\n",
                    ),
                    (
                        "",
                        true,
                        "<p class=\"mizar-source\">Source: <a href=\"../../sources/src/one.miz.html#L1\">line 1</a></p>\n",
                    ),
                ] {
                    let mut app = fixture([original, ""]);
                    if eof {
                        let end = app.artifacts[0].exports[0].source_range.end_byte;
                        app.artifacts[0].exports[0].source_range.start_byte = end;
                        app.summaries[0].exported_labels[0].source_range =
                            app.artifacts[0].exports[0].source_range;
                        app.summaries[0].refresh_interface_hash().unwrap();
                    }
                    let (imports, identities, sources) = authenticated(&mut app);
                    let before = (imports.clone(), identities.clone(), sources.clone());
                    let views = DocSourceViews::allocate(
                        &imports,
                        &identities,
                        &sources,
                        &app.root.join("site"),
                        SPEC,
                        destinations::auxiliary(&app),
                    )
                    .unwrap();
                    let artifact = &app.artifacts[0];
                    let export = &artifact.exports[0];
                    let page = views
                        .destinations()
                        .dedicated_item(&artifact.module, app.hash, export)
                        .unwrap()
                        .0;
                    assert_eq!(
                        views
                            .item_source_slot(&artifact.module, app.hash, export, page)
                            .unwrap(),
                        expected
                    );
                    for _ in 0..2 {
                        assert_eq!(
                            views
                                .item_source_template_fragment(
                                    &artifact.module,
                                    app.hash,
                                    export,
                                    page,
                                )
                                .unwrap(),
                            format!(
                                "<section class=\"mizar-source\"><h2>Source</h2>{expected}</section>\n"
                            )
                        );
                    }
                    for mutation in 0..6 {
                        let mut module = artifact.module.clone();
                        let mut publication = app.hash;
                        let mut forged = export.clone();
                        let mut containing_page = page;
                        match mutation {
                            0 => module.package_version = None,
                            1 => publication = mizar_session::hash_text("foreign publication"),
                            2 => forged.fully_qualified_name.push_str(".foreign"),
                            3 => forged.source_range.end_byte += 1,
                            4 => containing_page = "../foreign.html",
                            _ => containing_page = "unallocated.html",
                        }
                        let producer = views
                            .item_source_slot(&module, publication, &forged, containing_page)
                            .unwrap_err();
                        let template = views
                            .item_source_template_fragment(
                                &module,
                                publication,
                                &forged,
                                containing_page,
                            )
                            .unwrap_err();
                        assert_eq!(template.to_string(), producer.to_string());
                    }
                    assert_eq!((imports, identities, sources), before);
                }
                for (start, end) in [(0, 100), (5, 5)] {
                    let mut app = fixture(["::: α", ""]);
                    app.artifacts[0].exports[0].source_range.start_byte = start;
                    app.artifacts[0].exports[0].source_range.end_byte = end;
                    app.summaries[0].exported_labels[0].source_range =
                        app.artifacts[0].exports[0].source_range;
                    app.summaries[0].refresh_interface_hash().unwrap();
                    let (imports, identities, sources) = authenticated(&mut app);
                    let views = DocSourceViews::allocate(
                        &imports,
                        &identities,
                        &sources,
                        &app.root.join("site"),
                        SPEC,
                        destinations::auxiliary(&app),
                    )
                    .unwrap();
                    let artifact = &app.artifacts[0];
                    let export = &artifact.exports[0];
                    let page = views
                        .destinations()
                        .dedicated_item(&artifact.module, app.hash, export)
                        .unwrap()
                        .0;
                    let producer = views
                        .item_source_slot(&artifact.module, app.hash, export, page)
                        .unwrap_err();
                    assert_eq!(
                        views
                            .item_source_template_fragment(&artifact.module, app.hash, export, page)
                            .unwrap_err()
                            .to_string(),
                        producer.to_string()
                    );
                }
            }

            #[test]
            fn doc13_source_views_retain_exact_authenticated_binding() {
                let original = "\u{feff}::: café\r\ntheorem T: thesis;\r\n";
                let mut app = fixture([original, "::: other"]);
                let (imports, identities, sources) = authenticated(&mut app);
                let artifact = &app.artifacts[0];
                let digest = mizar_session::hash_text(original);
                assert_eq!(
                    sources
                        .original_text(&artifact.module, app.hash, &artifact.source_file, digest)
                        .unwrap(),
                    Some(original)
                );
                for mutation in 0..4 {
                    let mut module = artifact.module.clone();
                    let mut publication = app.hash;
                    let mut path = artifact.source_file.clone();
                    let mut digest = digest;
                    match mutation {
                        0 => module.package_version = Some("99.0.0".into()),
                        1 => publication = mizar_session::hash_text("foreign publication"),
                        2 => path.push_str(".foreign"),
                        _ => digest = mizar_session::hash_text("foreign original"),
                    }
                    assert!(
                        sources
                            .original_text(&module, publication, &path, digest)
                            .is_err()
                    );
                }
                // Rendering never reopens an independently changed or missing source file.
                std::fs::remove_file(app.root.join(&artifact.source_file)).unwrap();
                let views = DocSourceViews::allocate(
                    &imports,
                    &identities,
                    &sources,
                    &app.root.join("site"),
                    SPEC,
                    destinations::auxiliary(&app),
                )
                .unwrap();
                assert!(
                    views
                        .view(&artifact.module, app.hash, "Package")
                        .unwrap()
                        .unwrap()
                        .1
                        .contains("café\\u{d}")
                );
                let mut foreign = artifact.module.clone();
                foreign.package_version = None;
                assert!(views.view(&foreign, app.hash, "Package").is_err());
                assert!(
                    views
                        .view(
                            &artifact.module,
                            mizar_session::hash_text("foreign"),
                            "Package"
                        )
                        .is_err()
                );
            }

            #[test]
            fn doc13_source_views_original_rows_and_eof_points_are_exact() {
                for (original, rows, last_line) in [
                    ("", "<li id=\"L1\"><pre><code></code></pre></li>\n", 1),
                    (
                        "::: α\n",
                        "<li id=\"L1\"><pre><code>::: α</code></pre></li>\n<li id=\"L2\"><pre><code></code></pre></li>\n",
                        2,
                    ),
                    (
                        "::: α\r\n::: β\rγ",
                        "<li id=\"L1\"><pre><code>::: α\\u{d}</code></pre></li>\n<li id=\"L2\"><pre><code>::: β\\u{d}γ</code></pre></li>\n",
                        2,
                    ),
                ] {
                    let mut app = fixture([original, ""]);
                    let (imports, identities, sources) = authenticated(&mut app);
                    let views = DocSourceViews::allocate(
                        &imports,
                        &identities,
                        &sources,
                        &app.root.join("site"),
                        SPEC,
                        destinations::auxiliary(&app),
                    )
                    .unwrap();
                    let artifact = &app.artifacts[0];
                    let (path, html) = views
                        .view(&artifact.module, app.hash, "Package")
                        .unwrap()
                        .unwrap();
                    assert!(
                        html.contains(&format!("<ol class=\"mizar-source-lines\">{rows}</ol>\n")),
                        "{html}"
                    );
                    let (loaded, _) = mizar_session::normalize_source_text(original);
                    assert_eq!(
                        views
                            .loaded_source_slot(
                                &artifact.module,
                                app.hash,
                                &[TextRange::new(loaded.len(), loaded.len())],
                                path
                            )
                            .unwrap(),
                        format!(
                            "<p class=\"mizar-source\">Source: <a href=\"one.miz.html#L{last_line}\">line {last_line}</a></p>\n"
                        )
                    );
                    for range in [
                        TextRange::new(0, loaded.len() + 1),
                        TextRange { start: 1, end: 0 },
                    ] {
                        assert!(
                            views
                                .loaded_source_slot(&artifact.module, app.hash, &[range], path)
                                .is_err()
                        );
                    }
                    if !original.is_empty() {
                        let inside_utf8 = loaded.find('α').unwrap() + 1;
                        assert!(
                            views
                                .loaded_source_slot(
                                    &artifact.module,
                                    app.hash,
                                    &[TextRange::new(inside_utf8, inside_utf8)],
                                    path
                                )
                                .is_err()
                        );
                    }
                }
            }

            #[test]
            fn doc13_source_views_order_repeats_and_exclusive_ends() {
                let original = "::: α\n::: β\n::: γ\n";
                let mut app = fixture([original, ""]);
                let (imports, identities, sources) = authenticated(&mut app);
                let views = DocSourceViews::allocate(
                    &imports,
                    &identities,
                    &sources,
                    &app.root.join("site"),
                    SPEC,
                    destinations::auxiliary(&app),
                )
                .unwrap();
                let artifact = &app.artifacts[0];
                let (path, _) = views
                    .view(&artifact.module, app.hash, "Package")
                    .unwrap()
                    .unwrap();
                let beta = original.find('β').unwrap();
                let gamma = original.find('γ').unwrap();
                let ranges = [
                    TextRange::new(beta, gamma),
                    TextRange::new(0, 0),
                    TextRange::new(beta, beta),
                    TextRange::new(original.len(), original.len()),
                ];
                assert_eq!(
                    views
                        .loaded_source_slot(&artifact.module, app.hash, &ranges, path)
                        .unwrap(),
                    "<p class=\"mizar-source\">Source: <a href=\"one.miz.html#L2\">line 2</a>; <a href=\"one.miz.html#L1\">line 1</a>; <a href=\"one.miz.html#L2\">line 2</a>; <a href=\"one.miz.html#L4\">line 4</a></p>\n"
                );
                let page = views
                    .destinations()
                    .dedicated_item(&artifact.module, app.hash, &artifact.exports[0])
                    .unwrap()
                    .0;
                assert_eq!(
                    views
                        .item_source_slot(&artifact.module, app.hash, &artifact.exports[0], page)
                        .unwrap(),
                    "<p class=\"mizar-source\">Source: <a href=\"../../sources/src/one.miz.html#L1\">line 1</a></p>\n"
                );
                let mut forged = artifact.exports[0].clone();
                forged.source_range.end_byte = 0;
                assert!(
                    views
                        .item_source_slot(&artifact.module, app.hash, &forged, page)
                        .is_err()
                );
            }

            #[test]
            fn doc13_source_views_share_only_identical_bindings_and_namespace() {
                let mut app = fixture(["::: same", "::: same"]);
                let (imports, identities, sources) = authenticated(&mut app);
                let table = destinations::auxiliary(&app);
                let allocate = |table| {
                    DocSourceViews::allocate(
                        &imports,
                        &identities,
                        &sources,
                        &app.root.join("site"),
                        SPEC,
                        table,
                    )
                };
                let views = allocate(table.clone()).unwrap();
                assert_eq!(
                    views
                        .view(&app.artifacts[0].module, app.hash, "Package")
                        .unwrap(),
                    views
                        .view(&app.artifacts[0].module, app.hash, "Package")
                        .unwrap()
                );
                assert_ne!(
                    views
                        .view(&app.artifacts[0].module, app.hash, "Package")
                        .unwrap()
                        .unwrap()
                        .0,
                    views
                        .view(&app.artifacts[1].module, app.hash, "Package")
                        .unwrap()
                        .unwrap()
                        .0
                );
                for path in [
                    "sources/src/one.miz.html",
                    "sources/src/one.miz.html/child.html",
                    "sources/src",
                    "SOURCES/extra.html",
                    "assets/source.html",
                    "search.json",
                ] {
                    let mut collision = table.clone();
                    collision.pages.push(DocPageAllocation {
                        path: path.into(),
                        module: None,
                        items: vec![],
                        section_ids: vec![],
                    });
                    assert!(allocate(collision).is_err(), "{path}");
                }
            }

            #[test]
            fn doc13_source_views_hostile_text_paths_and_shell_are_deterministic() {
                let original = "::: <script>&amp;\"'\t\u{1}\u{7f}\r\n";
                let mut app = fixture([original, ""]);
                let source = "src/nested/leaf.miz";
                let target = app.root.join(source);
                std::fs::create_dir_all(target.parent().unwrap()).unwrap();
                std::fs::write(target, original).unwrap();
                app.artifacts[0].source_file = source.into();
                app.artifacts[0].module.module_path = "nested.leaf".into();
                app.summaries[0].module = app.artifacts[0].module.clone();
                app.artifacts[0].exports[0].source_range.end_byte = 0;
                app.summaries[0].exported_labels[0].source_range =
                    app.artifacts[0].exports[0].source_range;
                app.summaries[0].refresh_interface_hash().unwrap();
                let (imports, identities, sources) = authenticated(&mut app);
                let views = DocSourceViews::allocate(
                    &imports,
                    &identities,
                    &sources,
                    &app.root.join("site"),
                    SPEC,
                    destinations::auxiliary(&app),
                )
                .unwrap();
                let artifact = &app.artifacts[0];
                let (path, html) = views
                    .view(&artifact.module, app.hash, "<&\"' {BODY}")
                    .unwrap()
                    .unwrap();
                assert_eq!(path, "sources/src/nested/leaf.miz.html");
                assert_eq!(
                    views
                        .view(&artifact.module, app.hash, "<&\"' {BODY}")
                        .unwrap()
                        .unwrap()
                        .1,
                    html
                );
                let version = app.manifest.package.package_version.as_deref().unwrap();
                assert_eq!(
                    html,
                    format!(
                        concat!(
                            "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n",
                            "<title>src/nested/leaf.miz</title>\n",
                            "<link rel=\"stylesheet\" href=\"../../../assets/style.css\">\n",
                            "<script defer src=\"../../../assets/search.js\"></script>\n",
                            "<script defer src=\"../../../assets/katex/client.js\"></script>\n</head>\n<body>\n",
                            "<header><span class=\"mizar-package\">&lt;&amp;&quot;&#39; {{BODY}}</span> <span class=\"mizar-version\">{version}</span></header>\n",
                            "<section class=\"mizar-search\" data-mizar-index=\"../../../search.json\"><label>Search <input type=\"search\" class=\"mizar-search-query\"></label><p class=\"mizar-search-status\" role=\"status\"></p><ul class=\"mizar-search-results\"></ul></section>\n",
                            "<main>\n<h1>src/nested/leaf.miz</h1>\n",
                            "<ol class=\"mizar-source-lines\"><li id=\"L1\"><pre><code>::: &lt;script&gt;&amp;amp;&quot;&#39;\t\\u{{1}}\\u{{7f}}\\u{{d}}</code></pre></li>\n",
                            "<li id=\"L2\"><pre><code></code></pre></li>\n</ol>\n</main>\n</body>\n</html>\n",
                        ),
                        version = version
                    )
                );
                let page = views
                    .destinations()
                    .dedicated_item(&artifact.module, app.hash, &artifact.exports[0])
                    .unwrap()
                    .0;
                assert_eq!(
                    views
                        .item_source_slot(&artifact.module, app.hash, &artifact.exports[0], page)
                        .unwrap(),
                    "<p class=\"mizar-source\">Source: <a href=\"../../../sources/src/nested/leaf.miz.html#L1\">line 1</a></p>\n"
                );
                assert_eq!(
                    views
                        .item_source_template_fragment(
                            &artifact.module,
                            app.hash,
                            &artifact.exports[0],
                            page,
                        )
                        .unwrap(),
                    "<section class=\"mizar-source\"><h2>Source</h2><p class=\"mizar-source\">Source: <a href=\"../../../sources/src/nested/leaf.miz.html#L1\">line 1</a></p>\n</section>\n"
                );
            }

            #[test]
            fn doc13_source_views_source_and_location_unavailability_stay_distinct() {
                let mut app = fixture(["::: source", "theorem U: thesis;"]);
                let (imports, identities, sources) = authenticated(&mut app);
                let views = DocSourceViews::allocate(
                    &imports,
                    &identities,
                    &sources,
                    &app.root.join("site"),
                    SPEC,
                    destinations::auxiliary(&app),
                )
                .unwrap();
                let artifact = &app.artifacts[0];
                let (path, _) = views
                    .view(&artifact.module, app.hash, "Package")
                    .unwrap()
                    .unwrap();
                assert_eq!(
                    views
                        .loaded_source_slot(&artifact.module, app.hash, &[], path)
                        .unwrap(),
                    "<p class=\"mizar-source-unavailable\">Source location unavailable</p>\n"
                );
                app.without_comment_projection = true;
                let (imports, identities, sources) = authenticated(&mut app);
                let before = (imports.clone(), identities.clone(), sources.clone());
                let views = DocSourceViews::allocate(
                    &imports,
                    &identities,
                    &sources,
                    &app.root.join("site"),
                    SPEC,
                    destinations::auxiliary(&app),
                )
                .unwrap();
                let legacy = &app.artifacts[1];
                assert!(
                    views
                        .view(&legacy.module, app.hash, "Package")
                        .unwrap()
                        .is_none()
                );
                let page = views
                    .destinations()
                    .dedicated_item(&legacy.module, app.hash, &legacy.exports[0])
                    .unwrap()
                    .0;
                assert_eq!(
                    views
                        .item_source_slot(&legacy.module, app.hash, &legacy.exports[0], page)
                        .unwrap(),
                    "<p class=\"mizar-source-unavailable\">Source unavailable</p>\n"
                );
                assert_eq!(
                    views
                        .item_source_template_fragment(
                            &legacy.module,
                            app.hash,
                            &legacy.exports[0],
                            page,
                        )
                        .unwrap(),
                    "<section class=\"mizar-source\"><h2>Source</h2><p class=\"mizar-source-unavailable\">Source unavailable</p>\n</section>\n"
                );
                assert_eq!((imports, identities, sources), before);
            }
        }

        mod coordinates {
            use super::*;
            use mizar_session::{SourceRange, TextRange};

            fn publication(package: &str, texts: [&str; 2]) -> Publication {
                let mut app = Publication::new(package, texts);
                for (index, text) in texts.into_iter().enumerate() {
                    let (loaded, _) = mizar_session::normalize_source_text(text);
                    let lexical = mizar_lexer::preprocess_source_for_lexing(&loaded).lexical_text;
                    let artifact = &mut app.artifacts[index];
                    for witness in &mut artifact.proof_witnesses {
                        witness.schema_version = mizar_artifact::proof_witness::current_schema_version();
                        witness.proof_status = mizar_artifact::proof_witness::ProofStatus::KernelVerified;
                    }
                    artifact.source_hash = mizar_session::hash_text(&loaded);
                    artifact.exports[0].export_kind = "theorem".into();
                    artifact.exports[0].source_range.start_byte = lexical.find("theorem").unwrap() as u64;
                    artifact.exports[0].source_range.end_byte = lexical.len() as u64;
                    app.summaries[index].source_hash = artifact.source_hash;
                    app.summaries[index].refresh_interface_hash().unwrap();
                }
                app.publish();
                app
            }

            fn span(text: &str, needle: &str) -> TextRange {
                let start = text.find(needle).unwrap();
                TextRange::new(start, start + needle.len())
            }

            #[test]
            fn doc13_coordinates_normalized_hashes_retain_original_utf8_offsets() {
                let originals = [
                    "::: café\ntheorem T: thesis;\n",
                    "\u{feff}::: café\r\ntheorem T: thesis;\r\n",
                ];
                let mut app = publication("coordinate-normalization", originals);
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let direct_by = authenticate_doc_direct_by(&imports, &[]).unwrap();
                let sources =
                    authenticate_doc_sources(&registry, &workspace, &imports, &[], &direct_by).unwrap();
                assert_eq!(app.artifacts[0].source_hash, app.artifacts[1].source_hash);
                let digests = app
                    .artifacts
                    .iter()
                    .map(|artifact| {
                        sources
                            .original_digest(&artifact.module, app.hash, &artifact.source_file)
                            .unwrap()
                    })
                    .collect::<Vec<_>>();
                assert_ne!(digests[0], digests[1]);
                for (index, original) in originals.into_iter().enumerate() {
                    let artifact = &app.artifacts[index];
                    assert_eq!(digests[index], mizar_session::hash_text(original));
                    let (loaded, _) = mizar_session::normalize_source_text(original);
                    let (mapped, coverage) = sources
                        .loaded_ranges(
                            &artifact.module,
                            app.hash,
                            &artifact.source_file,
                            digests[index],
                            &[span(&loaded, "café"), span(&loaded, "theorem")],
                        )
                        .unwrap();
                    assert_eq!(coverage, DocImportCoverage::Complete);
                    assert_eq!(mapped, [span(original, "café"), span(original, "theorem")]);
                    assert_eq!(&original[mapped[0].start..mapped[0].end], "café");
                }
            }

            #[test]
            fn doc13_coordinates_q3_containers_and_removed_comments_never_bridge() {
                let original = "::: > @requires α\n::: > β\ntheorem T: thesis by :: removed gap\n T;\n";
                let mut app = publication("coordinate-gaps", [original, "theorem U: thesis;"]);
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let projection = citation_projection(&app, 0, vec![DirectByTarget::Unmapped]);
                let direct_by = authenticate_doc_direct_by(&imports, &[&projection]).unwrap();
                let sources =
                    authenticate_doc_sources(&registry, &workspace, &imports, &[], &direct_by).unwrap();
                let attachments = doc7_attach(&plans[0]);
                let parsed = mizar_doc::markdown::parse_comments(&attachments, &[]);
                let block = &parsed.blocks[0];
                let requested = [span(&block.text, "β"), span(&block.text, "α")].map(|r| r.start..r.end);
                let (mapped, coverage) =
                    mizar_doc::markdown::original_ranges(&sources, &parsed, 0, &requested).unwrap();
                assert_eq!(coverage, DocImportCoverage::Complete);
                assert_eq!(mapped, [span(original, "β"), span(original, "α")]);
                let lexical = &app.frontend[0].preprocessed.lexical_text.text;
                let start = lexical.find("by").unwrap();
                let end = lexical.rfind("T;").unwrap() + 1;
                let (mapped, coverage) = sources
                    .lexical_ranges(
                        &projection,
                        &[SourceRange {
                            source_id: projection.captured_source().0,
                            start,
                            end,
                        }],
                    )
                    .unwrap();
                // Session source_map: synthetic whitespace has no authored original span.
                assert_eq!(coverage, DocImportCoverage::Incomplete);
                assert!(mapped.len() >= 2);
                assert_eq!(mapped.first().unwrap().start, original.find("by").unwrap());
                assert_eq!(
                    mapped.last().unwrap().end,
                    original.rfind("T;").unwrap() + 1
                );
                for range in &mapped {
                    assert!(!original[range.start..range.end].contains("removed gap"));
                }
                assert!(mapped.windows(2).any(|pair| pair[0].end < pair[1].start));
                let source_id = projection.captured_source().0;
                let missing = span(original, "removed gap");
                let missing = SourceRange {
                    source_id,
                    start: missing.start,
                    end: missing.end,
                };
                let target = projection.occurrences()[0].target_range;
                let (known, coverage) = sources
                    .citation_ranges(&projection, &[missing, target])
                    .unwrap();
                assert_eq!(coverage, DocImportCoverage::Incomplete);
                assert_eq!(
                    known,
                    [TextRange::new(
                        original.rfind("T;").unwrap(),
                        original.rfind("T;").unwrap() + 1
                    )]
                );
                assert_eq!(
                    sources.citation_ranges(&projection, &[missing]).unwrap(),
                    (vec![], DocImportCoverage::Unavailable)
                );
            }

            #[test]
            fn doc13_coordinates_repeated_self_ordinals_are_independent_of_endpoint_coverage() {
                let original =
                    "::: cited\ntheorem T: thesis proof thus thesis by T, T; thus thesis by T; end;";
                let mut app = publication("coordinate-ordinals", [original, "theorem U: thesis;"]);
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let own = DirectByTarget::Theorem(Box::new(theorem_endpoint(&app, 0)));
                let projection =
                    citation_projection(&app, 0, vec![own.clone(), own, DirectByTarget::Unmapped]);
                let direct_by = authenticate_doc_direct_by(&imports, &[&projection]).unwrap();
                assert_eq!(direct_by.citation_coverage(), DocImportCoverage::Incomplete);
                let sources =
                    authenticate_doc_sources(&registry, &workspace, &imports, &[], &direct_by).unwrap();
                let before = direct_by.clone();
                let mut mapped = Vec::new();
                for edge in projection.occurrences() {
                    let (ranges, coverage) = sources
                        .citation_ranges(&projection, &[edge.target_range])
                        .unwrap();
                    assert_eq!(coverage, DocImportCoverage::Complete);
                    assert_eq!(ranges.len(), 1);
                    assert_eq!(&original[ranges[0].start..ranges[0].end], "T");
                    mapped.push(ranges[0]);
                }
                assert_eq!(
                    projection
                        .occurrences()
                        .iter()
                        .map(|edge| (edge.by_ordinal, edge.target_ordinal))
                        .collect::<Vec<_>>(),
                    [(0, 0), (0, 1), (1, 0)]
                );
                assert!(mapped.windows(2).all(|pair| pair[0].end < pair[1].start));
                assert_eq!(direct_by, before);
                assert_eq!(imports.closure_coverage(), DocImportCoverage::Complete);
            }

            #[test]
            fn doc13_coordinates_partial_missing_and_available_empty_stay_distinct() {
                let mut app = publication(
                    "coordinate-coverage",
                    ["::: α\n::: β\ntheorem T: thesis;", "theorem U: thesis;"],
                );
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let direct_by = authenticate_doc_direct_by(&imports, &[]).unwrap();
                let sources =
                    authenticate_doc_sources(&registry, &workspace, &imports, &[], &direct_by).unwrap();
                let attachments = doc7_attach(&plans[0]);
                let mut parsed = mizar_doc::markdown::parse_comments(&attachments, &[]);
                let ranges = ["α", "β"].map(|needle| {
                    let r = span(&parsed.blocks[0].text, needle);
                    r.start..r.end
                });
                let removed = parsed.blocks[0].source_map.pop().unwrap();
                assert!(removed.0.start <= ranges[1].start && removed.0.end >= ranges[1].end);
                let (mapped, coverage) =
                    mizar_doc::markdown::original_ranges(&sources, &parsed, 0, &ranges).unwrap();
                assert_eq!(coverage, DocImportCoverage::Incomplete);
                assert_eq!(mapped, [span("::: α\n::: β\ntheorem T: thesis;", "α")]);
                parsed.blocks[0].source_map.clear();
                assert_eq!(
                    mizar_doc::markdown::original_ranges(&sources, &parsed, 0, &ranges).unwrap(),
                    (vec![], DocImportCoverage::Unavailable)
                );
                let artifact = &app.artifacts[0];
                let digest = sources
                    .original_digest(&artifact.module, app.hash, &artifact.source_file)
                    .unwrap();
                assert_eq!(
                    sources
                        .loaded_ranges(
                            &artifact.module,
                            app.hash,
                            &artifact.source_file,
                            digest,
                            &[]
                        )
                        .unwrap(),
                    (vec![], DocImportCoverage::Complete)
                );
                let legacy = &app.artifacts[1];
                assert_eq!(
                    sources.source_binding(&legacy.module, app.hash),
                    Some((legacy.source_file.as_str(), None))
                );
                assert_eq!(
                    sources
                        .loaded_ranges(
                            &legacy.module,
                            app.hash,
                            &legacy.source_file,
                            mizar_session::hash_text("theorem U: thesis;"),
                            &[]
                        )
                        .unwrap(),
                    (vec![], DocImportCoverage::Unavailable)
                );
            }

            #[test]
            fn doc13_coordinates_refuse_foreign_frames_tampering_and_invalid_boundaries() {
                let original = "::: café\ntheorem T: thesis by T;";
                let mut app = publication("coordinate-refusals", [original, "theorem U: thesis;"]);
                let (registry, workspace, plans, views) = context(&mut [&mut app]);
                let imports = authenticate_doc_imports(
                    &registry,
                    &workspace,
                    &plans[0],
                    &[],
                    &inputs(&app, &views[0]),
                )
                .unwrap();
                let projection = citation_projection(&app, 0, vec![DirectByTarget::Unmapped]);
                let direct_by = authenticate_doc_direct_by(&imports, &[&projection]).unwrap();
                let sources =
                    authenticate_doc_sources(&registry, &workspace, &imports, &[], &direct_by).unwrap();
                let artifact = &app.artifacts[0];
                let digest = mizar_session::hash_text(original);
                let good = span(original, "café");
                for (module, publication, path, original_digest, range) in [
                    (
                        artifact.module.clone(),
                        mizar_session::hash_text("foreign publication"),
                        artifact.source_file.clone(),
                        digest,
                        good,
                    ),
                    (
                        {
                            let mut m = artifact.module.clone();
                            m.package_version = Some("9.9.9".into());
                            m
                        },
                        app.hash,
                        artifact.source_file.clone(),
                        digest,
                        good,
                    ),
                    (
                        artifact.module.clone(),
                        app.hash,
                        "src/foreign.miz".into(),
                        digest,
                        good,
                    ),
                    (
                        artifact.module.clone(),
                        app.hash,
                        artifact.source_file.clone(),
                        mizar_session::hash_text("foreign original"),
                        good,
                    ),
                    (
                        artifact.module.clone(),
                        app.hash,
                        artifact.source_file.clone(),
                        digest,
                        TextRange::new(good.start, original.len() + 1),
                    ),
                    (
                        artifact.module.clone(),
                        app.hash,
                        artifact.source_file.clone(),
                        digest,
                        TextRange::new(good.end - 1, good.end),
                    ),
                ] {
                    assert!(
                        sources
                            .loaded_ranges(&module, publication, &path, original_digest, &[range])
                            .is_err()
                    );
                }
                let original_frontend = app.frontend[0].clone();
                for case in 0..3 {
                    app.frontend[0] = original_frontend.clone();
                    if case < 2 {
                        let source = &app.frontend[0].source;
                        let mut map = mizar_session::LoadingMap::identity(
                            source.source_id,
                            &source.source_text,
                            mizar_session::LoadingOrigin::DiskBytes {
                                normalized_path: source.normalized_path.clone(),
                            },
                        );
                        if case == 0 {
                            map.segments.clear();
                        } else {
                            map.origin = mizar_session::LoadingOrigin::Generated;
                        }
                        app.frontend[0].source.loading_map = Some(map);
                    } else {
                        app.frontend[0]
                            .preprocessed
                            .source_map
                            .preprocess_map
                            .segments
                            .clear();
                    }
                    let conflicting = citation_projection(&app, 0, vec![DirectByTarget::Unmapped]);
                    let conflicting = authenticate_doc_direct_by(&imports, &[&conflicting]).unwrap();
                    assert!(
                        authenticate_doc_sources(&registry, &workspace, &imports, &[], &conflicting)
                            .is_err()
                    );
                }
                app.frontend[0] = original_frontend;
                let foreign_source = app.frontend[1].source.source_id;
                let edge = projection.occurrences()[0].target_range;
                assert!(
                    sources
                        .lexical_ranges(
                            &projection,
                            &[SourceRange {
                                source_id: foreign_source,
                                start: edge.start,
                                end: edge.end
                            }]
                        )
                        .is_err()
                );
                assert!(
                    sources
                        .lexical_ranges(
                            &projection,
                            &[SourceRange {
                                source_id: edge.source_id,
                                start: edge.start,
                                end: usize::MAX
                            }]
                        )
                        .is_err()
                );
                let attachments = doc7_attach(&plans[0]);
                let mut parsed = mizar_doc::markdown::parse_comments(&attachments, &[]);
                let r = span(&parsed.blocks[0].text, "café");
                parsed.blocks[0].source_map[0].1.start += 1;
                assert!(
                    mizar_doc::markdown::original_ranges(&sources, &parsed, 0, std::slice::from_ref(&(r.start..r.end))).is_err()
                );
                let mut tampered = plans[0].clone();
                tampered
                    .index
                    .modules
                    .values_mut()
                    .next()
                    .unwrap()
                    .comment_projection = mizar_artifact::store::CanonicalJson::Null;
                assert!(
                    authenticate_doc_imports(
                        &registry,
                        &workspace,
                        &tampered,
                        &[],
                        &inputs(&app, &views[0])
                    )
                    .is_err()
                );
                let artifact_path = app
                    .root
                    .join(&plans[0].manifest.manifest.modules[0].artifact_file);
                let bytes = std::fs::read(&artifact_path).unwrap();
                std::fs::write(&artifact_path, b"invalid artifact").unwrap();
                assert!(matches!(
                    authenticate_doc_sources(&registry, &workspace, &imports, &[], &direct_by),
                    Err(DocBuildError::Publication(_))
                ));
                std::fs::write(artifact_path, bytes).unwrap();
                assert!(
                    authenticate_doc_sources(
                        &SnapshotRegistry::new(),
                        &workspace,
                        &imports,
                        &[],
                        &direct_by
                    )
                    .is_err()
                );
                let snapshot = registry.get(plans[0].snapshot).unwrap();
                let mut replacement = SnapshotInput {
                    workspace_root: snapshot.workspace_root,
                    source_versions: snapshot.source_versions,
                    dependency_artifacts: snapshot.dependency_artifacts,
                    lockfile_hash: snapshot.lockfile_hash,
                    toolchain: snapshot.toolchain,
                    verifier_config_hash: snapshot.verifier_config_hash,
                };
                replacement.verifier_config_hash = mizar_session::hash_text("superseded coordinates");
                registry
                    .create_snapshot(plans[0].build_request, replacement)
                    .unwrap();
                assert!(
                    authenticate_doc_sources(&registry, &workspace, &imports, &[], &direct_by).is_err()
                );
            }
        }
    }
}
