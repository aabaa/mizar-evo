//! Published claim-closure audit data and manifest transport.
//!
//! Validation here covers data shape and current bindings only; it does not
//! authenticate records or grant semantic authority to a closure.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use mizar_session::Hash;

use crate::{
    manifest::{ManifestFileReadOptions, read_manifest_file},
    module_summary::ModuleSummaryIdentity,
    registration_summary::ArtifactHashClass,
    store::{
        CanonicalJson, PublishedArtifactPath, PublishedArtifactReadOptions, SchemaVersion,
        artifact_hash_domain, read_published_artifact,
    },
};

/// Schema family for the typed claim-closure sidecar.
pub const CLAIM_CLOSURE_SCHEMA_FAMILY: &str = "mizar-artifact/claim-closure";
const VERSION: SchemaVersion = SchemaVersion::new(1, 0);

/// One source or authority node in a claim-dependency graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimRecord {
    /// Canonical identity of this node.
    pub identity: String,
    /// Lowercase hexadecimal fingerprint of the checked claim.
    pub fingerprint: String,
    /// `guarantee`, `assumption`, `unfinished`, or `builtin`.
    pub kind: String,
    /// `dependency`, `solver_trusted_batsat`, `explicit_assumption`,
    /// `unfinished_open`, `unfinished_draft`, or `admitted_builtin`.
    pub authority: String,
    /// Optional exact evidence target.
    pub evidence_target: Option<String>,
    /// Optional lowercase hexadecimal evidence hash.
    pub evidence_hash: Option<String>,
    /// Identities of records this record relies on.
    pub dependencies: Vec<String>,
    /// Canonical theorem guarantee identity for an internal assumption or
    /// unfinished node.
    pub declaration: Option<String>,
    /// Whether the producer considers this record complete.
    pub complete: bool,
}

/// Claim decision data for one selected theorem target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimDecision {
    /// Canonical identity of the selected theorem guarantee.
    pub target: String,
    /// `development`, `conditional`, `independent`, or `no_claim`.
    pub disposition: String,
    /// Ordered dependency paths represented as record identities.
    pub paths: Vec<Vec<String>>,
    /// Canonical theorem identity and fingerprint for each deliberate
    /// assumption.
    pub assumptions: Vec<(String, String)>,
    /// Identities of unfinished proof obligations.
    pub unfinished: Vec<String>,
}

/// Versioned, source-bound claim-closure audit data.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimClosure {
    /// Stable package id.
    pub package_id: String,
    /// Canonical module path.
    pub module_path: String,
    /// Exact source text hash.
    pub source_hash: Hash,
    /// Current claim-policy fingerprint.
    pub policy_fingerprint: Hash,
    /// The theorem profile used by the producer.
    pub profile: String,
    /// Whether the consumer requires independent proof evidence.
    pub proof_evidence: bool,
    /// Selected theorem guarantee identities.
    pub targets: Vec<String>,
    /// Approved canonical theorem identities and fingerprints.
    pub approvals: Vec<(String, String)>,
    /// All records needed by selected targets, including private records.
    pub records: Vec<ClaimRecord>,
    /// One decision for each selected target.
    pub decisions: Vec<ClaimDecision>,
}

/// Builds canonical JSON for claim-closure data.
pub fn claim_closure_json(closure: &ClaimClosure) -> Result<CanonicalJson, String> {
    validate(closure)?;
    object([
        ("schema_version", s(VERSION.to_string())),
        ("package_id", s(&closure.package_id)),
        ("module_path", s(&closure.module_path)),
        ("source_hash", s(hex(closure.source_hash))),
        ("policy_fingerprint", s(hex(closure.policy_fingerprint))),
        ("profile", s(&closure.profile)),
        (
            "proof_evidence",
            CanonicalJson::bool(closure.proof_evidence),
        ),
        ("targets", strings(&closure.targets)),
        ("approvals", pairs(&closure.approvals)),
        (
            "records",
            CanonicalJson::array(
                closure
                    .records
                    .iter()
                    .map(record_json)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        ),
        (
            "decisions",
            CanonicalJson::array(
                closure
                    .decisions
                    .iter()
                    .map(decision_json)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        ),
    ])
}

/// Reads and strictly validates a claim-closure canonical JSON value.
pub fn read_claim_closure(value: &CanonicalJson) -> Result<ClaimClosure, String> {
    let f = obj(value, "$")?;
    known(
        f,
        &[
            "schema_version",
            "package_id",
            "module_path",
            "source_hash",
            "policy_fingerprint",
            "profile",
            "proof_evidence",
            "targets",
            "approvals",
            "records",
            "decisions",
        ],
        "$",
    )?;
    let version = text(f, "schema_version", "$")?;
    if version != VERSION.to_string() {
        return Err(format!("$.schema_version: expected 1.0, found {version}"));
    }
    let closure = ClaimClosure {
        package_id: text(f, "package_id", "$")?,
        module_path: text(f, "module_path", "$")?,
        source_hash: parse_hash(&text(f, "source_hash", "$")?, "$.source_hash")?,
        policy_fingerprint: parse_hash(
            &text(f, "policy_fingerprint", "$")?,
            "$.policy_fingerprint",
        )?,
        profile: text(f, "profile", "$")?,
        proof_evidence: boolean(f, "proof_evidence", "$")?,
        targets: array_field(f, "targets", "$", text_value)?,
        approvals: array_field(f, "approvals", "$", pair_value)?,
        records: array_field(f, "records", "$", record_value)?,
        decisions: array_field(f, "decisions", "$", decision_value)?,
    };
    validate(&closure)?;
    Ok(closure)
}

/// Reads the uniquely bound claim-closure sidecar from a validated manifest.
pub fn read_manifest_claim_closure(
    root: impl AsRef<Path>,
    module: &ModuleSummaryIdentity,
    source_hash: Hash,
    policy_fingerprint: Hash,
    targets: &[String],
) -> Result<ClaimClosure, String> {
    let root = root.as_ref();
    let read = read_manifest_file(
        root,
        ManifestFileReadOptions {
            validate_references: true,
            validate_witness_files: true,
            validate_development_artifacts: true,
            expected_manifest_hash: None,
        },
    )
    .map_err(|e| e.to_string())?;
    let mut matches = read.manifest.development_artifacts.iter().filter(|entry| {
        entry.kind == CLAIM_CLOSURE_SCHEMA_FAMILY && entry.related_module.as_ref() == Some(module)
    });
    let entry = matches
        .next()
        .ok_or("manifest has no claim-closure sidecar for the requested module")?;
    if matches.next().is_some() {
        return Err("manifest has multiple claim-closure sidecars for the requested module".into());
    }
    let hash = entry
        .artifact_hash
        .as_ref()
        .ok_or("claim-closure entry has no artifact hash")?;
    if hash.class != ArtifactHashClass::Artifact
        || hash.schema_family != CLAIM_CLOSURE_SCHEMA_FAMILY
        || hash.schema_version != VERSION
    {
        return Err("claim-closure entry has an incompatible artifact hash".into());
    }
    let path = PublishedArtifactPath::new(&entry.path).map_err(|e| e.to_string())?;
    let domain = artifact_hash_domain(CLAIM_CLOSURE_SCHEMA_FAMILY, VERSION);
    let sidecar = read_published_artifact(
        root,
        &path,
        PublishedArtifactReadOptions {
            artifact_hash_domain: Some(&domain),
            expected_artifact_hash: Some(hash.digest),
            ..PublishedArtifactReadOptions::default()
        },
    )
    .map_err(|e| e.to_string())?;
    let closure = read_claim_closure(&sidecar.value)?;
    if closure.package_id != module.package_id
        || closure.package_id != read.manifest.package.package_id
        || module.package_version != read.manifest.package.package_version
        || module.lockfile_identity != read.manifest.package.lockfile_identity
        || module.language_edition != read.manifest.language_edition
        || closure.module_path != module.module_path
        || closure.source_hash != source_hash
        || closure.policy_fingerprint != policy_fingerprint
        || closure.targets.as_slice() != targets
    {
        return Err("claim-closure sidecar does not match the requested current binding".into());
    }
    Ok(closure)
}

fn validate(c: &ClaimClosure) -> Result<(), String> {
    nonempty(&c.package_id, "$.package_id")?;
    nonempty(&c.module_path, "$.module_path")?;
    nonempty(&c.profile, "$.profile")?;
    ordered(&c.targets, "$.targets")?;
    ordered(&c.approvals, "$.approvals")?;
    let mut approved = BTreeSet::new();
    for (id, fp) in &c.approvals {
        nonempty(id, "$.approvals.identity")?;
        check_hash(fp, "$.approvals.fingerprint")?;
        if !approved.insert(id) {
            return Err(format!("$.approvals: duplicate identity `{id}`"));
        }
    }
    ordered_by(&c.records, |r| &r.identity, "$.records")?;
    ordered_by(&c.decisions, |d| &d.target, "$.decisions")?;
    let records = c
        .records
        .iter()
        .map(|r| (r.identity.as_str(), r))
        .collect::<BTreeMap<_, _>>();
    for (i, r) in c.records.iter().enumerate() {
        let p = format!("$.records[{i}]");
        nonempty(&r.identity, &format!("{p}.identity"))?;
        check_hash(&r.fingerprint, &format!("{p}.fingerprint"))?;
        ordered(&r.dependencies, &format!("{p}.dependencies"))?;
        for dep in &r.dependencies {
            nonempty(dep, &format!("{p}.dependencies"))?;
            if !records.contains_key(dep.as_str()) {
                return Err(format!("{p}: missing dependency `{dep}`"));
            }
        }
        match (
            r.kind.as_str(),
            r.authority.as_str(),
            r.declaration.as_deref(),
        ) {
            ("guarantee", "dependency" | "solver_trusted_batsat", None)
            | ("assumption", "explicit_assumption", Some(_))
            | ("unfinished", "unfinished_open" | "unfinished_draft", Some(_))
            | ("builtin", "admitted_builtin", None) => (),
            _ => return Err(format!("{p}: invalid kind, authority, or declaration")),
        }
        if let Some(decl) = &r.declaration {
            nonempty(decl, &format!("{p}.declaration"))?;
            if records
                .get(decl.as_str())
                .is_none_or(|r| r.kind != "guarantee")
            {
                return Err(format!("{p}: declaration `{decl}` is not a guarantee"));
            }
        }
        match (&r.evidence_target, &r.evidence_hash) {
            (Some(target), Some(hash)) => {
                nonempty(target, &format!("{p}.evidence_target"))?;
                check_hash(hash, &format!("{p}.evidence_hash"))?;
            }
            (None, None) => (),
            _ => {
                return Err(format!(
                    "{p}: evidence target and hash must appear together"
                ));
            }
        }
    }
    acyclic(&c.records)?;
    for target in &c.targets {
        nonempty(target, "$.targets")?;
        if records
            .get(target.as_str())
            .is_none_or(|r| r.kind != "guarantee")
        {
            return Err(format!("$.targets: `{target}` is not a guarantee record"));
        }
    }
    if c.decisions.len() != c.targets.len()
        || c.decisions
            .iter()
            .map(|d| d.target.as_str())
            .ne(c.targets.iter().map(String::as_str))
    {
        return Err("$.decisions: must cover targets exactly in sorted order".into());
    }
    for (i, d) in c.decisions.iter().enumerate() {
        let p = format!("$.decisions[{i}]");
        nonempty(&d.target, &format!("{p}.target"))?;
        if !matches!(
            d.disposition.as_str(),
            "development" | "conditional" | "independent" | "no_claim"
        ) {
            return Err(format!("{p}: unsupported disposition `{}`", d.disposition));
        }
        ordered(&d.paths, &format!("{p}.paths"))?;
        for path in &d.paths {
            if path.is_empty() {
                return Err(format!("{p}: empty dependency path"));
            }
            let mut seen = BTreeSet::new();
            for id in path {
                nonempty(id, &format!("{p}.paths"))?;
                if !records.contains_key(id.as_str()) || !seen.insert(id) {
                    return Err(format!("{p}: missing or repeated path record `{id}`"));
                }
            }
        }
        ordered(&d.assumptions, &format!("{p}.assumptions"))?;
        for (id, fp) in &d.assumptions {
            nonempty(id, &format!("{p}.assumptions"))?;
            check_hash(fp, &format!("{p}.assumptions"))?;
            if records
                .get(id.as_str())
                .is_none_or(|r| r.kind != "guarantee" || r.fingerprint != *fp)
            {
                return Err(format!("{p}: unknown or stale assumption `{id}`"));
            }
        }
        ordered(&d.unfinished, &format!("{p}.unfinished"))?;
        for id in &d.unfinished {
            nonempty(id, &format!("{p}.unfinished"))?;
            if records
                .get(id.as_str())
                .is_none_or(|r| r.kind != "guarantee")
                || !records
                    .values()
                    .any(|r| r.kind == "unfinished" && r.declaration.as_ref() == Some(id))
            {
                return Err(format!("{p}: unknown unfinished record `{id}`"));
            }
        }
    }
    Ok(())
}

fn acyclic(records: &[ClaimRecord]) -> Result<(), String> {
    let mut left = records
        .iter()
        .map(|r| (r.identity.as_str(), r.dependencies.len()))
        .collect::<BTreeMap<_, _>>();
    let mut users = BTreeMap::<&str, Vec<&str>>::new();
    for r in records {
        for dep in &r.dependencies {
            users.entry(dep).or_default().push(&r.identity);
        }
    }
    let mut ready = left
        .iter()
        .filter_map(|(id, n)| (*n == 0).then_some(*id))
        .collect::<BTreeSet<_>>();
    let mut count = 0;
    while let Some(id) = ready.pop_first() {
        count += 1;
        if let Some(rows) = users.get(id) {
            for user in rows {
                let n = left.get_mut(user).expect("references validated");
                *n -= 1;
                if *n == 0 {
                    ready.insert(user);
                }
            }
        }
    }
    if count != records.len() {
        Err("$.records: dependency graph contains a cycle".into())
    } else {
        Ok(())
    }
}

fn record_json(r: &ClaimRecord) -> Result<CanonicalJson, String> {
    object([
        ("identity", s(&r.identity)),
        ("fingerprint", s(&r.fingerprint)),
        ("kind", s(&r.kind)),
        ("authority", s(&r.authority)),
        ("evidence_target", opt(&r.evidence_target)),
        ("evidence_hash", opt(&r.evidence_hash)),
        ("dependencies", strings(&r.dependencies)),
        ("declaration", opt(&r.declaration)),
        ("complete", CanonicalJson::bool(r.complete)),
    ])
}

fn decision_json(d: &ClaimDecision) -> Result<CanonicalJson, String> {
    object([
        ("target", s(&d.target)),
        ("disposition", s(&d.disposition)),
        (
            "paths",
            CanonicalJson::array(d.paths.iter().map(|p| strings(p))),
        ),
        ("assumptions", pairs(&d.assumptions)),
        ("unfinished", strings(&d.unfinished)),
    ])
}

fn record_value(v: &CanonicalJson, p: &str) -> Result<ClaimRecord, String> {
    let f = obj(v, p)?;
    known(
        f,
        &[
            "identity",
            "fingerprint",
            "kind",
            "authority",
            "evidence_target",
            "evidence_hash",
            "dependencies",
            "declaration",
            "complete",
        ],
        p,
    )?;
    Ok(ClaimRecord {
        identity: text(f, "identity", p)?,
        fingerprint: text(f, "fingerprint", p)?,
        kind: text(f, "kind", p)?,
        authority: text(f, "authority", p)?,
        evidence_target: opt_text(f, "evidence_target", p)?,
        evidence_hash: opt_text(f, "evidence_hash", p)?,
        dependencies: array_field(f, "dependencies", p, text_value)?,
        declaration: opt_text(f, "declaration", p)?,
        complete: boolean(f, "complete", p)?,
    })
}

fn decision_value(v: &CanonicalJson, p: &str) -> Result<ClaimDecision, String> {
    let f = obj(v, p)?;
    known(
        f,
        &[
            "target",
            "disposition",
            "paths",
            "assumptions",
            "unfinished",
        ],
        p,
    )?;
    Ok(ClaimDecision {
        target: text(f, "target", p)?,
        disposition: text(f, "disposition", p)?,
        paths: array_field(f, "paths", p, |v, p| array(v, p, text_value))?,
        assumptions: array_field(f, "assumptions", p, pair_value)?,
        unfinished: array_field(f, "unfinished", p, text_value)?,
    })
}

fn pair_value(v: &CanonicalJson, p: &str) -> Result<(String, String), String> {
    let CanonicalJson::Array(values) = v else {
        return Err(format!("{p}: expected a two-string array"));
    };
    if values.len() != 2 {
        return Err(format!("{p}: expected exactly two values"));
    }
    Ok((
        text_value(&values[0], &format!("{p}[0]"))?,
        text_value(&values[1], &format!("{p}[1]"))?,
    ))
}

fn array_field<T>(
    f: &BTreeMap<String, CanonicalJson>,
    key: &str,
    p: &str,
    parse: impl FnMut(&CanonicalJson, &str) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    array(required(f, key, p)?, &format!("{p}.{key}"), parse)
}

fn array<T>(
    v: &CanonicalJson,
    p: &str,
    mut parse: impl FnMut(&CanonicalJson, &str) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let CanonicalJson::Array(values) = v else {
        return Err(format!("{p}: expected an array"));
    };
    values
        .iter()
        .enumerate()
        .map(|(i, v)| parse(v, &format!("{p}[{i}]")))
        .collect()
}

fn text(f: &BTreeMap<String, CanonicalJson>, key: &str, p: &str) -> Result<String, String> {
    text_value(required(f, key, p)?, &format!("{p}.{key}"))
}

fn text_value(v: &CanonicalJson, p: &str) -> Result<String, String> {
    match v {
        CanonicalJson::String(s) => Ok(s.clone()),
        _ => Err(format!("{p}: expected a string")),
    }
}

fn opt_text(
    f: &BTreeMap<String, CanonicalJson>,
    key: &str,
    p: &str,
) -> Result<Option<String>, String> {
    match required(f, key, p)? {
        CanonicalJson::Null => Ok(None),
        CanonicalJson::String(s) => Ok(Some(s.clone())),
        _ => Err(format!("{p}.{key}: expected a string or null")),
    }
}

fn boolean(f: &BTreeMap<String, CanonicalJson>, key: &str, p: &str) -> Result<bool, String> {
    match required(f, key, p)? {
        CanonicalJson::Bool(b) => Ok(*b),
        _ => Err(format!("{p}.{key}: expected a boolean")),
    }
}

fn required<'a>(
    f: &'a BTreeMap<String, CanonicalJson>,
    key: &str,
    p: &str,
) -> Result<&'a CanonicalJson, String> {
    f.get(key)
        .ok_or_else(|| format!("{p}.{key}: required field is missing"))
}

fn obj<'a>(v: &'a CanonicalJson, p: &str) -> Result<&'a BTreeMap<String, CanonicalJson>, String> {
    match v {
        CanonicalJson::Object(f) => Ok(f),
        _ => Err(format!("{p}: expected an object")),
    }
}

fn known(f: &BTreeMap<String, CanonicalJson>, allowed: &[&str], p: &str) -> Result<(), String> {
    if let Some(k) = f.keys().find(|k| !allowed.contains(&k.as_str())) {
        return Err(format!("{p}: unknown field `{k}`"));
    }
    Ok(())
}

fn object<I: IntoIterator<Item = (K, CanonicalJson)>, K: Into<String>>(
    fields: I,
) -> Result<CanonicalJson, String> {
    CanonicalJson::object(fields).map_err(|e| e.to_string())
}

fn s(value: impl Into<String>) -> CanonicalJson {
    CanonicalJson::string(value)
}
fn opt(value: &Option<String>) -> CanonicalJson {
    value
        .as_ref()
        .map_or(CanonicalJson::Null, CanonicalJson::string)
}
fn strings(values: &[String]) -> CanonicalJson {
    CanonicalJson::array(values.iter().map(s))
}
fn pairs(values: &[(String, String)]) -> CanonicalJson {
    CanonicalJson::array(
        values
            .iter()
            .map(|(a, b)| CanonicalJson::array([s(a), s(b)])),
    )
}

fn nonempty(s: &str, p: &str) -> Result<(), String> {
    if s.is_empty() {
        Err(format!("{p}: value must not be empty"))
    } else {
        Ok(())
    }
}
fn ordered<T: Ord>(xs: &[T], p: &str) -> Result<(), String> {
    if xs.windows(2).any(|w| w[0] >= w[1]) {
        Err(format!("{p}: values must be sorted and unique"))
    } else {
        Ok(())
    }
}
fn ordered_by<T, K: Ord>(xs: &[T], key: impl Fn(&T) -> &K, p: &str) -> Result<(), String> {
    if xs.windows(2).any(|w| key(&w[0]) >= key(&w[1])) {
        Err(format!("{p}: values must be sorted and unique"))
    } else {
        Ok(())
    }
}

fn check_hash(s: &str, p: &str) -> Result<(), String> {
    parse_hash(s, p).map(|_| ())
}
fn parse_hash(s: &str, p: &str) -> Result<Hash, String> {
    if s.len() != Hash::BYTE_LEN * 2 {
        return Err(format!(
            "{p}: hash must have 64 lowercase hexadecimal characters"
        ));
    }
    let mut bytes = [0; Hash::BYTE_LEN];
    for (i, pair) in s.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let digit = |b| match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            _ => None,
        };
        bytes[i] = (digit(pair[0])
            .ok_or_else(|| format!("{p}: hash must use lowercase hexadecimal"))?
            << 4)
            | digit(pair[1]).ok_or_else(|| format!("{p}: hash must use lowercase hexadecimal"))?;
    }
    Ok(Hash::from_bytes(bytes))
}

fn hex(hash: Hash) -> String {
    let mut encoded = String::with_capacity(Hash::BYTE_LEN * 2);
    for byte in hash.as_bytes() {
        encoded.push_str(&format!("{byte:02x}"));
    }
    encoded
}
