use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

use mizar_session::{Edition, PackageId, ToolchainInfo, WorkspaceRoot};
use semver::Version;
use serde::Deserialize;
use toml::{Table, Value};

const CURRENT_STABLE_EDITION: &str = "2025";
const PACKAGE_ID_PATTERN: &str = "[a-z][a-z0-9]*(?:_[a-z0-9]+)*";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageManifest {
    pub name: String,
    pub version: Version,
    pub authors: Vec<String>,
    pub license: String,
    pub description: String,
    pub edition: Edition,
    pub toolchain_constraint: Option<VersionConstraint>,
    pub dependencies: Vec<ManifestDependency>,
    pub dev_dependencies: Vec<ManifestDependency>,
    pub verifier: VerifierConfig,
    pub build: BuildConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceManifest {
    pub members: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lockfile {
    pub schema_version: u64,
    pub toolchain_version: Option<Version>,
    pub packages: Vec<LockedPackage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedPackage {
    pub name: String,
    pub version: Version,
    pub source: LockSource,
    pub dependencies: Vec<LockedDependency>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedDependency {
    pub name: String,
    pub version: Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LockSource {
    Workspace { path: String },
    Registry { registry: String, checksum: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestDependency {
    pub package_id: String,
    pub version: VersionConstraint,
    pub kind: DependencyKind,
    pub features: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum DependencyKind {
    Normal,
    Dev,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VersionConstraint {
    Exact(Version),
    Caret(Version),
    Tilde(Version),
    Range(Vec<VersionComparator>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionComparator {
    pub op: VersionComparison,
    pub version: Version,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum VersionComparison {
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifierConfig {
    pub max_axioms: u32,
    pub atp_timeout: u32,
    pub default_solver: Solver,
    pub computation_replay: bool,
    pub require_kernel_certificates: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Solver {
    Auto,
    Vampire,
    E,
    Cvc5,
    Z3,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildConfig {
    pub incremental: bool,
    pub cache_dir: String,
    pub artifact_dir: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRequest {
    pub workspace_root: WorkspaceRoot,
    pub dependency_selection: DependencySelection,
    pub toolchain: ToolchainInfo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DependencySelection {
    Normal,
    NormalAndDev,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspacePackage {
    pub member_path: String,
    pub manifest: PackageManifest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlan {
    pub workspace_root: WorkspaceRoot,
    pub packages: Vec<PackagePlan>,
    pub dependency_graph: DependencyGraph,
    pub lockfile: Lockfile,
    pub toolchain: ToolchainInfo,
    pub verifier_config: WorkspaceVerifierConfig,
    pub build_config: WorkspaceBuildConfig,
}

impl BuildPlan {
    /// Compares the recorded lock version with each available package constraint.
    /// Returns outer None without a version; registry rows remain unknown.
    /// This raw comparison does not authenticate metadata or validate a toolchain pin.
    pub fn recorded_toolchain_matches(
        &self,
    ) -> Option<impl Iterator<Item = (&PackagePlan, Option<bool>)>> {
        let version = self.lockfile.toolchain_version.as_ref()?;
        Some(self.packages.iter().map(move |package| {
            let matches = match &package.source {
                PackagePlanSource::Workspace { .. } => Some(
                    package
                        .toolchain_constraint
                        .as_ref()
                        .is_none_or(|constraint| constraint.matches(version)),
                ),
                PackagePlanSource::Registry { .. } => None,
            };
            (package, matches)
        }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagePlan {
    pub package_id: PackageId,
    pub version: Version,
    pub source: PackagePlanSource,
    pub edition: Edition,
    pub toolchain_constraint: Option<VersionConstraint>,
    pub dependencies: Vec<ResolvedPackageDependency>,
    pub verifier_config: VerifierConfig,
    pub build_config: BuildConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackagePlanSource {
    Workspace {
        root: String,
        source_root: String,
        manifest_path: String,
    },
    Registry {
        registry: String,
        checksum: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPackageDependency {
    pub package_id: String,
    pub requested: VersionConstraint,
    pub resolved: Version,
    pub kind: DependencyKind,
    pub features: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyGraph {
    pub edges: Vec<DependencyEdge>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyEdge {
    pub dependent: String,
    pub dependency: String,
    pub kind: DependencyKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceVerifierConfig {
    pub packages: Vec<PackageVerifierConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageVerifierConfig {
    pub package_id: String,
    pub config: VerifierConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceBuildConfig {
    pub packages: Vec<PackageBuildConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageBuildConfig {
    pub package_id: String,
    pub config: BuildConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedPackageManifest {
    pub package_id: PackageId,
    pub manifest: PackageManifest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestDiagnostics {
    diagnostics: Vec<ManifestDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestDiagnostic {
    pub location: DiagnosticLocation,
    pub kind: ManifestDiagnosticKind,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticLocation {
    pub path: String,
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ManifestDiagnosticKind {
    InvalidToml,
    MissingField,
    UnknownField,
    InvalidType,
    InvalidPackageId { expected: &'static str },
    InvalidVersion,
    InvalidVersionConstraint,
    InvalidWorkspaceMemberPath,
    DuplicateWorkspaceMember,
    InvalidBuildPath,
    InvalidSolver,
    InvalidLockfileSchema,
    DuplicateLockPackage,
    DuplicateDependency,
    MissingLockPackage,
    LockVersionMismatch,
    UnknownLockedDependency,
    InvalidLockSource,
    InvalidDependencyVersion,
    DuplicatePackageId,
    UnsupportedEdition,
    DependencyCycle,
    DuplicateFeature,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ManifestValidationError {
    InvalidPackageId {
        package_id: String,
        expected: &'static str,
    },
}

impl PackageManifest {
    #[must_use]
    pub fn package_id(&self) -> PackageId {
        PackageId::new(self.name.clone())
    }
}

impl ManifestDiagnostics {
    #[must_use]
    pub fn new(mut diagnostics: Vec<ManifestDiagnostic>) -> Self {
        sort_diagnostics(&mut diagnostics);
        Self { diagnostics }
    }

    #[must_use]
    pub fn diagnostics(&self) -> &[ManifestDiagnostic] {
        &self.diagnostics
    }

    #[must_use]
    pub fn into_diagnostics(self) -> Vec<ManifestDiagnostic> {
        self.diagnostics
    }
}

impl ManifestDiagnostic {
    fn new(
        path: impl Into<String>,
        key: impl Into<String>,
        kind: ManifestDiagnosticKind,
        value: Option<String>,
    ) -> Self {
        Self {
            location: DiagnosticLocation {
                path: path.into(),
                key: key.into(),
            },
            kind,
            value,
        }
    }
}

impl Default for VerifierConfig {
    fn default() -> Self {
        Self {
            max_axioms: 128,
            atp_timeout: 30,
            default_solver: Solver::Auto,
            computation_replay: false,
            require_kernel_certificates: true,
        }
    }
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            incremental: true,
            cache_dir: ".mizar-cache".to_owned(),
            artifact_dir: "build".to_owned(),
        }
    }
}

pub fn lockfile_content_hash(lockfile: &Lockfile) -> mizar_session::Hash {
    use mizar_artifact::store::{
        CanonicalJson::{Array, String},
        canonical_json_string,
    };

    let mut packages = lockfile
        .packages
        .iter()
        .map(|package| {
            let mut dependencies = package
                .dependencies
                .iter()
                .map(|dependency| {
                    Array(vec![
                        String(dependency.name.clone()),
                        String(dependency.version.to_string()),
                    ])
                })
                .collect::<Vec<_>>();
            dependencies.sort_by_cached_key(canonical_json_string);
            let source = match &package.source {
                LockSource::Workspace { path } => {
                    Array(vec![String("workspace".into()), String(path.clone())])
                }
                LockSource::Registry { registry, checksum } => Array(vec![
                    String("registry".into()),
                    String(registry.clone()),
                    String(checksum.clone()),
                ]),
            };
            Array(vec![
                String(package.name.clone()),
                String(package.version.to_string()),
                source,
                Array(dependencies),
            ])
        })
        .collect::<Vec<_>>();
    packages.sort_by_cached_key(canonical_json_string);
    let mut content = vec![String(lockfile.schema_version.to_string()), Array(packages)];
    let profile = if let Some(version) = &lockfile.toolchain_version {
        content.push(String(version.to_string()));
        "mizar-build/parsed-lock-content/v2"
    } else {
        "mizar-build/parsed-lock-content/v1"
    };
    mizar_session::hash_text(&format!(
        "{profile}\n{}",
        canonical_json_string(&Array(content))
    ))
}

pub fn workspace_config_content_hash(
    verifier: &WorkspaceVerifierConfig,
    build: &WorkspaceBuildConfig,
) -> mizar_session::Hash {
    use mizar_artifact::store::{
        CanonicalJson::{Array, Bool, Integer, String},
        canonical_json_string,
    };
    let mut verifier_records = verifier
        .packages
        .iter()
        .map(|package| {
            let solver = match package.config.default_solver {
                Solver::Auto => "auto",
                Solver::Vampire => "vampire",
                Solver::E => "e",
                Solver::Cvc5 => "cvc5",
                Solver::Z3 => "z3",
            };
            Array(vec![
                String(package.package_id.clone()),
                Integer(i64::from(package.config.max_axioms)),
                Integer(i64::from(package.config.atp_timeout)),
                String(solver.into()),
                Bool(package.config.computation_replay),
                Bool(package.config.require_kernel_certificates),
            ])
        })
        .collect::<Vec<_>>();
    let mut build_records = build
        .packages
        .iter()
        .map(|package| {
            Array(vec![
                String(package.package_id.clone()),
                Bool(package.config.incremental),
                String(package.config.cache_dir.clone()),
                String(package.config.artifact_dir.clone()),
            ])
        })
        .collect::<Vec<_>>();
    verifier_records.sort_by_cached_key(canonical_json_string);
    build_records.sort_by_cached_key(canonical_json_string);
    let content = Array(vec![Array(verifier_records), Array(build_records)]);
    mizar_session::hash_text(&format!(
        "mizar-build/package-config-content/v1\n{}",
        canonical_json_string(&content)
    ))
}

/// Scoped Cargo verification requirements; false never cancels another scope's minimum.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct CargoPolicySettings {
    pub proof_evidence: bool,
    pub optional_checks: Option<bool>,
    pub allow: Vec<(String, String)>,
}

/// Base and named-profile settings retain their independent scope.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct CargoVerificationSettings {
    pub base: CargoPolicySettings,
    pub profiles: BTreeMap<String, CargoPolicySettings>,
}

fn cargo_verification_settings(
    value: Option<&serde_json::Value>,
) -> Result<CargoVerificationSettings, String> {
    let Some(value) = value else {
        return Ok(CargoVerificationSettings::default());
    };
    let object = value.as_object().ok_or("Mizar metadata must be a table")?;
    for key in object.keys() {
        if matches!(
            key.as_str(),
            "replay"
                | "computation_replay"
                | "exact_profile"
                | "exact-profile"
                | "public_replay"
                | "public-replay"
        ) {
            return Err(format!("retired Cargo policy setting: {key}"));
        }
    }
    // Non-policy Mizar extensions retain their existing owners.
    let mut base = serde_json::Map::new();
    for key in ["proof_evidence", "optional_checks", "assumptions"] {
        if let Some(value) = object.get(key) {
            base.insert(key.to_owned(), value.clone());
        }
    }
    if let Some(verifier) = object.get("verifier") {
        let verifier = verifier
            .as_object()
            .ok_or("Mizar verifier must be a table")?;
        for key in verifier.keys() {
            if matches!(
                key.as_str(),
                "proof_evidence" | "optional_checks" | "assumptions" | "profile"
            ) {
                return Err(format!(
                    "misplaced Cargo verification setting: verifier.{key}; use \
                     [package.metadata.mizar] or [workspace.metadata.mizar] directly \
                     (named profiles use metadata.mizar.profile.<name>)"
                ));
            }
            if matches!(
                key.as_str(),
                "replay"
                    | "computation_replay"
                    | "exact_profile"
                    | "exact-profile"
                    | "public_replay"
                    | "public-replay"
            ) {
                return Err(format!("retired Cargo policy setting: {key}"));
            }
        }
    }
    let parse = |value: serde_json::Value| -> Result<CargoPolicySettings, String> {
        if value
            .get("optional_checks")
            .is_some_and(|value| !value.is_boolean())
        {
            return Err("optional_checks must be a Boolean".to_owned());
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Settings {
            #[serde(default)]
            proof_evidence: bool,
            optional_checks: Option<bool>,
            #[serde(default)]
            assumptions: Assumptions,
        }
        #[derive(Default, Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Assumptions {
            #[serde(default)]
            allow: Vec<BTreeMap<String, String>>,
        }
        let settings: Settings = serde_json::from_value(value)
            .map_err(|e| format!("invalid Cargo verification policy: {e}"))?;
        let mut identities = BTreeSet::new();
        let mut allow = Vec::new();
        for allowance in settings.assumptions.allow {
            if allowance.len() != 2
                || !allowance.contains_key("identity")
                || !allowance.contains_key("fingerprint")
                || allowance.values().any(|v| v.trim().is_empty())
                || !identities.insert(allowance["identity"].clone())
            {
                return Err("invalid or duplicate Cargo assumption allowance".to_owned());
            }
            allow.push((
                allowance["identity"].clone(),
                allowance["fingerprint"].clone(),
            ));
        }
        allow.sort();
        Ok(CargoPolicySettings {
            proof_evidence: settings.proof_evidence,
            optional_checks: settings.optional_checks,
            allow,
        })
    };
    let mut settings = CargoVerificationSettings {
        base: parse(serde_json::Value::Object(base))?,
        profiles: BTreeMap::new(),
    };
    if let Some(profiles) = object.get("profile") {
        for (name, value) in profiles
            .as_object()
            .ok_or("Mizar profile must be a table")?
        {
            if !matches!(name.as_str(), "dev" | "publish" | "release") {
                return Err(format!("unsupported Cargo verification profile: {name}"));
            }
            settings
                .profiles
                .insert(name.clone(), parse(value.clone())?);
        }
    }
    Ok(settings)
}

/// Reads Cargo inputs once and binds their policy and membership to the native configuration.
/// A missing Cargo.toml alone selects the historical native transport profile.
pub fn read_active_workspace_config(
    plan: &BuildPlan,
) -> Result<
    (
        mizar_session::Hash,
        Option<BTreeMap<CargoPackageKey, CargoPackage>>,
    ),
    String,
> {
    let legacy = workspace_config_content_hash(&plan.verifier_config, &plan.build_config);
    match std::fs::symlink_metadata(
        std::path::Path::new(plan.workspace_root.as_str()).join("Cargo.toml"),
    ) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok((legacy, None)),
        Err(error) => return Err(format!("Cargo policy input: {error}")),
        Ok(_) => {}
    }
    let version = plan
        .lockfile
        .toolchain_version
        .as_ref()
        .ok_or("Cargo policy requires a recorded toolchain version")?;
    let packages = read_cargo_workspace(&plan.workspace_root, version)?;
    let records = packages
        .iter()
        .map(|(key, package)| {
            serde_json::json!([
                key.name,
                key.version.to_string(),
                key.source,
                package.package_id.as_str(),
                package.workspace_member,
                package.policy,
                package.workspace_policy,
                package.edition.as_str(),
                package
                    .files
                    .iter()
                    .map(|file| (&file.normalized_path, &file.source_relative_path))
                    .collect::<Vec<_>>(),
                package
                    .dependencies
                    .iter()
                    .map(|(name, key)| (name, &key.name, key.version.to_string(), &key.source))
                    .collect::<Vec<_>>()
            ])
        })
        .collect::<Vec<_>>();
    let hash = mizar_session::hash_text(&format!(
        "mizar-build/active-cargo-policy/v1\n{}\n{}",
        mizar_session::lower_hex(legacy.as_bytes()),
        serde_json::Value::Array(records)
    ));
    Ok((hash, Some(packages)))
}

/// Validated package quality rules. No rule contributes to verifier policy.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DependencyPolicy {
    enabled: Option<bool>,
    #[serde(default)]
    deny: Vec<DependencyRule<String>>,
    #[serde(default)]
    allow: Vec<DependencyRule<Vec<String>>>,
    #[serde(default)]
    limit: Vec<DependencyLimit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct DependencyRule<T> {
    from: String,
    to: T,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct DependencyLimit {
    from: String,
    max_direct_modules: Option<u64>,
    max_transitive_modules: Option<u64>,
}

impl DependencyPolicy {
    fn parse(
        value: &serde_json::Value,
        dependencies: &BTreeMap<String, CargoPackageKey>,
    ) -> Result<Option<Self>, String> {
        let invalid = "invalid dependency_policy";
        if !value.is_object()
            || ["deny", "allow", "limit"].iter().any(|k| {
                value.get(k).is_some_and(|v| {
                    v.as_array()
                        .is_none_or(|a| a.iter().any(|row| !row.is_object()))
                })
            })
        {
            return Err(invalid.into());
        }
        let policy: Self =
            serde_json::from_value(value.clone()).map_err(|e| format!("{invalid}: {e}"))?;
        let valid = |s: &str| {
            if s == "**" {
                return true;
            }
            let path = s.strip_suffix(".**").unwrap_or(s);
            let root = path.split('.').next().unwrap_or_default();
            path.split('.')
                .all(crate::module_index::is_language_identifier)
                // A rename can also spell another dependency's canonical root.
                && (!dependencies.contains_key(root)
                    || dependencies.values().any(|key| key.name == root))
        };
        if policy.deny.iter().any(|r| !valid(&r.from) || !valid(&r.to))
            || policy
                .allow
                .iter()
                .any(|r| !valid(&r.from) || r.to.is_empty() || r.to.iter().any(|s| !valid(s)))
            || policy.limit.iter().any(|r| {
                !valid(&r.from) || r.max_direct_modules.or(r.max_transitive_modules).is_none()
            })
        {
            return Err(invalid.into());
        }
        Ok(policy.enabled.unwrap_or(true).then_some(policy))
    }

    /// Index targets by resolved identity. Distinct versions can have equal paths.
    pub fn violations(
        &self,
        source: &str,
        direct: usize,
        targets: &[&str],
    ) -> Vec<(String, Option<usize>)> {
        let matches = |pattern: &str, path: &str| {
            pattern == "**"
                || pattern == path
                || pattern.strip_suffix(".**").is_some_and(|p| {
                    path == p
                        || path
                            .strip_prefix(p)
                            .is_some_and(|tail| tail.starts_with('.'))
                })
        };
        let mut failures = Vec::new();
        let allow: BTreeSet<_> = self
            .allow
            .iter()
            .filter(|r| matches(&r.from, source))
            .flat_map(|r| &r.to)
            .collect();
        for (i, target) in targets.iter().enumerate() {
            let mut denied = false;
            for rule in &self.deny {
                if matches(&rule.from, source) && matches(&rule.to, target) {
                    failures.push((format!("deny {} -> {}", rule.from, rule.to), Some(i)));
                    denied = true;
                }
            }
            if !denied && !allow.is_empty() && !allow.iter().any(|p| matches(p, target)) {
                failures.push((format!("allow union {allow:?}"), Some(i)));
            }
        }
        for r in &self.limit {
            if matches(&r.from, source) {
                for (name, count, bound) in [
                    ("max_direct_modules", direct, r.max_direct_modules),
                    (
                        "max_transitive_modules",
                        targets.len(),
                        r.max_transitive_modules,
                    ),
                ] {
                    if let Some(max) = bound
                        && count as u64 > max
                    {
                        failures.push((format!("limit {} {name}: {count} > {max}", r.from), None));
                    }
                }
            }
        }
        failures.sort();
        failures
    }
}

/// A Cargo resolution identity, independent of import spelling and native features.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CargoPackageKey {
    pub name: String,
    pub version: Version,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoPackage {
    pub root: std::path::PathBuf,
    pub package_id: PackageId,
    pub edition: Edition,
    pub files: Vec<crate::module_index::WorkspaceSourceFile>,
    pub dependencies: BTreeMap<String, CargoPackageKey>,
    pub policy: CargoVerificationSettings,
    pub workspace_policy: CargoVerificationSettings,
    pub dependency_policy: Option<DependencyPolicy>,
    pub workspace_member: bool,
}

impl CargoPackage {
    /// Source documentation supports a sibling of src so all source links stay package-relative.
    pub fn documentation_directory(&self) -> Result<String, String> {
        let manifest =
            std::fs::read_to_string(self.root.join("Cargo.toml")).map_err(|e| e.to_string())?;
        let table = manifest.parse::<Table>().map_err(|e| e.to_string())?;
        let Some(dir) = table
            .get("package")
            .and_then(|p| p.get("metadata"))
            .and_then(|m| m.get("mizar"))
            .and_then(|m| m.get("doc_dir"))
        else {
            return Ok("docs".into());
        };
        let dir = dir.as_str().ok_or("invalid doc_dir")?;
        let dir = dir.strip_suffix('/').unwrap_or(dir);
        if dir.is_empty()
            || dir.starts_with('.')
            || matches!(dir, "src" | "target")
            || !dir
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return Err("unsupported doc_dir".into());
        }
        Ok(dir.into())
    }
}

/// Snapshot the closed default-export inputs before Cargo selection and on use.
/// When rechecking, the exact bytes hashed must also reproduce the selected policy.
pub fn default_runtime_hash(
    root: &std::path::Path,
    selected: Option<&CargoPackage>,
) -> Option<mizar_session::Hash> {
    let workspace = root
        .ancestors()
        .find(|dir| dir.join("Cargo.toml").is_file() && dir.join("Cargo.lock").is_file())?;
    let mut hash = mizar_session::domain_hasher("mizar-build/default-runtime/v1");
    for (path, scope) in [
        (root.join("Cargo.toml"), "package"),
        (workspace.join("Cargo.toml"), "workspace"),
        (workspace.join("Cargo.lock"), "lock"),
    ] {
        if !path.symlink_metadata().ok()?.is_file() || path.canonicalize().ok()? != path {
            return None;
        }
        let bytes = std::fs::read(path).ok()?;
        if scope != "lock"
            && let Some(package) = selected
        {
            let manifest = std::str::from_utf8(&bytes).ok()?.parse::<Table>().ok()?;
            let settings = manifest
                .get(scope)
                .and_then(|s| s.get("metadata"))
                .and_then(|m| m.get("mizar"));
            if settings.is_some_and(|m| {
                ["representation", "binding", "export"]
                    .iter()
                    .any(|key| m.get(*key).is_some())
            }) {
                return None;
            }
            let json = settings.map(serde_json::to_value).transpose().ok()?;
            let expected = if scope == "package" {
                &package.policy
            } else {
                &package.workspace_policy
            };
            if cargo_verification_settings(json.as_ref()).ok()? != *expected {
                return None;
            }
        }
        hash.update(&(bytes.len() as u64).to_le_bytes())
            .update(&bytes);
    }
    Some(mizar_session::Hash::from_bytes(*hash.finalize().as_bytes()))
}

/// Read a locked, offline Cargo workspace. Session owns source text and snapshots.
pub fn read_cargo_workspace(
    root: &WorkspaceRoot,
    toolchain: &Version,
) -> Result<BTreeMap<CargoPackageKey, CargoPackage>, String> {
    use std::{fs, path::PathBuf, process::Command};

    let root: PathBuf = std::path::Path::new(root.as_str()).components().collect();
    if !fs::symlink_metadata(&root)
        .map_err(|e| e.to_string())?
        .is_dir()
    {
        return Err("Cargo workspace root must be an ordinary directory".into());
    }
    for path in [root.join("Cargo.toml"), root.join("Cargo.lock")] {
        if !fs::symlink_metadata(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .is_file()
        {
            return Err(format!("unsupported Cargo input: {}", path.display()));
        }
    }
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(&root)
        .args(["metadata", "--format-version", "1", "--locked", "--offline"])
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    cargo_workspace_from_metadata(&root, toolchain, output.stdout)
}

fn cargo_workspace_from_metadata(
    root: &std::path::Path,
    toolchain: &Version,
    output: Vec<u8>,
) -> Result<BTreeMap<CargoPackageKey, CargoPackage>, String> {
    use crate::module_index::{is_language_identifier, native_source_files};
    use std::{fs, path::PathBuf};

    // Decode only the identity, edge and Mizar fields of metadata format 1.
    #[derive(Deserialize)]
    struct Metadata {
        workspace_root: PathBuf,
        packages: Vec<Package>,
        resolve: Resolve,
        workspace_members: Vec<String>,
        metadata: Option<Extensions>,
    }
    #[derive(Deserialize)]
    struct Package {
        id: String,
        name: String,
        version: String,
        source: Option<String>,
        manifest_path: PathBuf,
        metadata: Option<Extensions>,
        dependencies: Vec<Dependency>,
        features: BTreeMap<String, Vec<String>>,
        targets: Vec<Target>,
    }
    #[derive(Deserialize)]
    struct Target {
        name: String,
        kind: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Extensions {
        mizar: Option<serde_json::Value>,
    }
    #[derive(Deserialize)]
    struct Dependency {
        name: String,
        rename: Option<String>,
        path: Option<PathBuf>,
        source: Option<String>,
        req: String,
        optional: bool,
        kind: Option<String>,
        target: Option<String>,
    }
    #[derive(Deserialize)]
    struct Resolve {
        nodes: Vec<Node>,
    }
    #[derive(Deserialize)]
    struct Node {
        id: String,
        deps: Vec<Edge>,
        features: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Edge {
        pkg: String,
        name: String,
        dep_kinds: Vec<Kind>,
    }
    #[derive(Deserialize)]
    struct Kind {
        kind: Option<String>,
        target: Option<String>,
    }

    let metadata: Metadata =
        serde_json::from_slice(&output).map_err(|e| format!("invalid Cargo metadata: {e}"))?;
    drop(output);
    if metadata.workspace_root != root {
        return Err("Cargo resolved a different workspace".into());
    }

    let workspace_policy =
        cargo_verification_settings(metadata.metadata.as_ref().and_then(|m| m.mizar.as_ref()))?;
    let mut by_id = BTreeMap::new();
    let mut keys = BTreeMap::new();
    let mut packages = BTreeMap::new();
    for package in &metadata.packages {
        if by_id.insert(&package.id, package).is_some() {
            return Err("duplicate Cargo package identity".into());
        }
        let path = &package.manifest_path;
        if !fs::symlink_metadata(path)
            .map_err(|e| e.to_string())?
            .is_file()
            || fs::canonicalize(path).map_err(|e| e.to_string())? != *path
        {
            return Err(format!("unsupported Cargo manifest: {}", path.display()));
        }
        let directory = path.parent().ok_or("missing Cargo package directory")?;
        let mizar = package.metadata.as_ref().and_then(|m| m.mizar.as_ref());
        if mizar.is_none()
            && matches!(fs::symlink_metadata(directory.join("src")), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        {
            continue;
        }
        let package_id = PackageId::new(&package.id);
        let files = native_source_files(directory, &package_id)?;
        if mizar.is_none() && files.is_empty() {
            continue;
        }
        validate_package_id_spelling(&package.name).map_err(|e| e.to_string())?;
        if !is_language_identifier(&package.name) || package.name == "core" {
            return Err(format!("invalid Mizar package root: {}", package.name));
        }
        let edition = mizar
            .and_then(|m| m.get("edition"))
            .map(|v| {
                v.as_str()
                    .ok_or("invalid Cargo metadata: Mizar edition must be a string")
            })
            .transpose()?
            .unwrap_or(CURRENT_STABLE_EDITION);
        if !matches!(edition, "2025" | "2026") {
            return Err(format!("unsupported Mizar edition: {edition}"));
        }
        if let Some(req) = mizar
            .and_then(|m| m.get("toolchain"))
            .map(|v| {
                v.as_str()
                    .ok_or("invalid Cargo metadata: Mizar toolchain must be a string")
            })
            .transpose()?
            && !semver::VersionReq::parse(req)
                .map_err(|e| {
                    format!(
                        "invalid Mizar toolchain constraint for {}: {e}",
                        package.name
                    )
                })?
                .matches(toolchain)
        {
            return Err(format!(
                "{} requires Mizar {req}, found {toolchain}",
                package.name
            ));
        }
        let key = CargoPackageKey {
            name: package.name.clone(),
            version: Version::parse(&package.version).map_err(|e| e.to_string())?,
            source: package.source.as_ref().unwrap_or(&package.id).clone(),
        };
        let input = CargoPackage {
            root: directory.to_owned(),
            package_id,
            edition: Edition::new(edition),
            files,
            dependencies: BTreeMap::new(),
            policy: cargo_verification_settings(mizar)?,
            dependency_policy: None,
            workspace_member: metadata.workspace_members.contains(&package.id),
            workspace_policy: if metadata.workspace_members.contains(&package.id) {
                workspace_policy.clone()
            } else {
                CargoVerificationSettings::default()
            },
        };
        if packages.insert(key.clone(), input).is_some() {
            return Err("duplicate Cargo package identity".into());
        }
        keys.insert(&package.id, key);
    }

    let mut nodes = BTreeMap::new();
    for node in &metadata.resolve.nodes {
        if nodes.insert(&node.id, node).is_some() {
            return Err("duplicate Cargo resolution node".into());
        }
    }
    for (id, key) in &keys {
        let package = by_id[id];
        let node = nodes.get(id).ok_or("missing Cargo resolution node")?;
        // Cargo can repeat a kind/target for aliases sharing one Rust name.
        // Keep every resolved package here, including native-only libraries.
        let mut edges = Vec::new();
        for edge in &node.deps {
            let targets: BTreeSet<_> = edge
                .dep_kinds
                .iter()
                .filter(|k| k.kind.is_none())
                .map(|k| &k.target)
                .collect();
            for target in targets {
                let resolved = by_id.get(&edge.pkg).ok_or("missing Cargo dependency")?;
                edges.push((edge, *resolved, target));
            }
        }

        // Activated features include implicit dep:name entries. A weak
        // name?/feature reference does not activate an optional dependency.
        let enabled: BTreeSet<_> = node
            .features
            .iter()
            .filter_map(|feature| package.features.get(feature))
            .flatten()
            .filter_map(|item| {
                item.strip_prefix("dep:")
                    .or_else(|| item.split_once('/').map(|(name, _)| name))
            })
            .filter(|name| !name.ends_with('?'))
            .collect();
        let mut names = vec![None; edges.len()];
        let mut redirects = Vec::new();
        for dep in &package.dependencies {
            let name = dep.rename.as_ref().unwrap_or(&dep.name);
            if dep.kind.is_some() || (dep.optional && !enabled.contains(name.as_str())) {
                continue;
            }
            let alias = dep.rename.as_ref().map(|s| s.replace('-', "_"));
            let req = semver::VersionReq::parse(&dep.req).map_err(|e| e.to_string())?;
            let mut direct = Vec::new();
            let mut redirected = Vec::new();
            for (i, (edge, resolved, target)) in edges.iter().enumerate() {
                if dep.name != resolved.name || &dep.target != *target {
                    continue;
                }
                let rust_name = match &alias {
                    Some(alias) => alias == &edge.name,
                    None => resolved.targets.iter().any(|t| {
                        let libs = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];
                        t.name == edge.name && t.kind.iter().any(|k| libs.contains(&k.as_str()))
                    }),
                };
                if !rust_name {
                    continue;
                }
                let version = Version::parse(&resolved.version).map_err(|e| e.to_string())?;
                if dep.req != "*" && !req.matches(&version) {
                    continue;
                }
                if let Some(path) = &dep.path {
                    if resolved.manifest_path.parent() == Some(path) {
                        direct.push(i);
                    }
                } else if let Some(source) = &dep.source {
                    if resolved.source.as_ref().is_some_and(|actual| {
                        actual == source
                            || actual
                                .strip_prefix(source)
                                .is_some_and(|s| s.starts_with('#'))
                    }) {
                        direct.push(i);
                    } else {
                        redirected.push(i);
                    }
                }
            }
            match direct.as_slice() {
                [i] if names[*i].is_none() => names[*i] = Some(name),
                [] if !redirected.is_empty() => redirects.push((name, redirected)),
                [] => return Err(format!("missing Cargo dependency edge: {name}")),
                _ => return Err(format!("ambiguous Cargo dependency root: {name}")),
            }
        }
        // A Cargo patch can change the source. Only a unique remaining
        // association is usable after accounting for direct source owners.
        while !redirects.is_empty() {
            let count = redirects.len();
            for (_, candidates) in &mut redirects {
                candidates.retain(|&i| names[i].is_none());
            }
            for (name, candidates) in redirects.extract_if(.., |(_, c)| c.len() == 1) {
                let slot = &mut names[candidates[0]];
                if slot.is_some() {
                    return Err(format!("ambiguous Cargo dependency root: {name}"));
                }
                *slot = Some(name);
            }
            if redirects.len() == count {
                return Err("unresolved Cargo dependency roots".into());
            }
        }
        let names = names
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or("missing Cargo dependency spelling")?;

        let inputs = packages.get_mut(key).ok_or("missing Cargo package")?;
        for ((edge, _, _), name) in edges.into_iter().zip(names) {
            let Some(target) = keys.get(&edge.pkg) else {
                continue;
            };
            if !is_language_identifier(name)
                || name == "core"
                || name == &key.name
                || inputs
                    .dependencies
                    .get(name)
                    .is_some_and(|old| old != target)
            {
                return Err(format!(
                    "invalid or ambiguous Mizar dependency root: {name}"
                ));
            }
            inputs
                .dependencies
                .entry(name.clone())
                .or_insert_with(|| target.clone());
        }
        if let Some(value) = package
            .metadata
            .as_ref()
            .and_then(|m| m.mizar.as_ref())
            .and_then(|m| m.get("dependency_policy"))
        {
            inputs.dependency_policy = DependencyPolicy::parse(value, &inputs.dependencies)?;
        }
    }
    Ok(packages)
}

pub fn read_native_workspace_inputs(
    root: &WorkspaceRoot,
) -> Result<(Vec<WorkspacePackage>, Lockfile), String> {
    use std::{fs, io::ErrorKind, path::Path};

    let root = Path::new(root.as_str())
        .components()
        .collect::<std::path::PathBuf>();
    if !fs::symlink_metadata(&root)
        .map_err(|error| error.to_string())?
        .is_dir()
    {
        return Err("workspace root must be an ordinary directory".into());
    }
    let root = fs::canonicalize(root).map_err(|error| error.to_string())?;
    if root.to_str().is_none() {
        return Err("workspace root must be UTF-8".into());
    }
    let workspace_path = root.join("mizar.workspace");
    let members = match fs::symlink_metadata(&workspace_path) {
        Err(error) if error.kind() == ErrorKind::NotFound => vec![".".to_owned()],
        Err(error) => return Err(error.to_string()),
        Ok(metadata) => {
            if !metadata.is_file() {
                return Err("workspace manifest must be an ordinary file".into());
            }
            let text = fs::read_to_string(workspace_path).map_err(|error| error.to_string())?;
            parse_workspace_manifest(&text)
                .map_err(|error| error.to_string())?
                .members
        }
    };
    let mut packages = Vec::new();
    for member_path in members {
        let mut member_root = root.clone();
        if member_path != "." {
            for component in Path::new(&member_path).components() {
                member_root.push(component);
                if !fs::symlink_metadata(&member_root)
                    .map_err(|error| error.to_string())?
                    .is_dir()
                {
                    return Err("workspace member must contain only ordinary directories".into());
                }
            }
        }
        let member_root = fs::canonicalize(member_root).map_err(|error| error.to_string())?;
        if !member_root.starts_with(&root) || member_root.to_str().is_none() {
            return Err("workspace member must remain inside the UTF-8 workspace root".into());
        }
        let manifest_path = member_root.join("mizar.pkg");
        if !fs::symlink_metadata(&manifest_path)
            .map_err(|error| error.to_string())?
            .is_file()
        {
            return Err("package manifest must be an ordinary file".into());
        }
        let text = fs::read_to_string(manifest_path).map_err(|error| error.to_string())?;
        packages.push(WorkspacePackage {
            member_path,
            manifest: parse_package_manifest(&text).map_err(|error| error.to_string())?,
        });
    }
    let lock_path = root.join("mizar.lock");
    if !fs::symlink_metadata(&lock_path)
        .map_err(|error| error.to_string())?
        .is_file()
    {
        return Err("workspace lock must be an ordinary file".into());
    }
    let text = fs::read_to_string(lock_path).map_err(|error| error.to_string())?;
    let lockfile = parse_lockfile(&text).map_err(|error| error.to_string())?;
    Ok((packages, lockfile))
}

pub fn parse_package_manifest(input: &str) -> Result<PackageManifest, ManifestDiagnostics> {
    let document = parse_toml_document("<package manifest>", input)?;
    let mut diagnostics = Vec::new();
    collect_unknown_fields(
        "<package manifest>",
        "",
        &document,
        &[
            "package",
            "dependencies",
            "dev-dependencies",
            "verifier",
            "build",
        ],
        &mut diagnostics,
    );

    let Some(package_table) =
        required_table("<package manifest>", &document, "package", &mut diagnostics)
    else {
        return Err(ManifestDiagnostics::new(diagnostics));
    };

    let manifest = parse_package_manifest_from_tables(package_table, &document, &mut diagnostics);
    finish_with_diagnostics(manifest, diagnostics)
}

pub fn parse_workspace_manifest(input: &str) -> Result<WorkspaceManifest, ManifestDiagnostics> {
    let document = parse_toml_document("<workspace manifest>", input)?;
    let mut diagnostics = Vec::new();
    collect_unknown_fields(
        "<workspace manifest>",
        "",
        &document,
        &["workspace"],
        &mut diagnostics,
    );

    let Some(workspace_table) = required_table(
        "<workspace manifest>",
        &document,
        "workspace",
        &mut diagnostics,
    ) else {
        return Err(ManifestDiagnostics::new(diagnostics));
    };

    collect_unknown_fields(
        "<workspace manifest>",
        "workspace",
        workspace_table,
        &["members"],
        &mut diagnostics,
    );

    let members = read_string_array(
        "<workspace manifest>",
        workspace_table,
        "workspace.members",
        &mut diagnostics,
    )
    .unwrap_or_default();
    let members = validate_workspace_members(members, &mut diagnostics);

    finish_with_diagnostics(WorkspaceManifest { members }, diagnostics)
}

pub fn parse_lockfile(input: &str) -> Result<Lockfile, ManifestDiagnostics> {
    let document = parse_toml_document("<lockfile>", input)?;
    let mut diagnostics = Vec::new();
    collect_unknown_fields(
        "<lockfile>",
        "",
        &document,
        &["schema_version", "toolchain_version", "package"],
        &mut diagnostics,
    );

    let schema_version =
        read_u64("<lockfile>", &document, "schema_version", &mut diagnostics).unwrap_or_default();
    if schema_version != 1 {
        diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            "schema_version",
            ManifestDiagnosticKind::InvalidLockfileSchema,
            Some(schema_version.to_string()),
        ));
    }

    let toolchain_version = read_optional_string(
        "<lockfile>",
        &document,
        "toolchain_version",
        &mut diagnostics,
    )
    .and_then(|value| {
        parse_version(
            "<lockfile>",
            "toolchain_version",
            &value,
            ManifestDiagnosticKind::InvalidVersion,
            &mut diagnostics,
        )
    });

    let mut packages = parse_locked_packages(&document, &mut diagnostics);
    packages.sort_by(|left, right| left.name.cmp(&right.name));
    validate_locked_package_uniqueness(&packages, &mut diagnostics);
    validate_locked_dependency_targets(&packages, &mut diagnostics);

    finish_with_diagnostics(
        Lockfile {
            schema_version,
            toolchain_version,
            packages,
        },
        diagnostics,
    )
}

pub fn validate_package_manifest(
    manifest: &PackageManifest,
) -> Result<ValidatedPackageManifest, ManifestValidationError> {
    validate_package_id_spelling(&manifest.name)?;
    Ok(ValidatedPackageManifest {
        package_id: manifest.package_id(),
        manifest: manifest.clone(),
    })
}

pub fn validate_package_id_spelling(package_id: &str) -> Result<(), ManifestValidationError> {
    if is_lowercase_snake_case_package_id(package_id) {
        Ok(())
    } else {
        Err(ManifestValidationError::InvalidPackageId {
            package_id: package_id.to_owned(),
            expected: PACKAGE_ID_PATTERN,
        })
    }
}

pub fn validate_lockfile_for_workspace(
    manifests: &[PackageManifest],
    lockfile: &Lockfile,
) -> Result<(), ManifestDiagnostics> {
    let mut diagnostics = Vec::new();
    let workspace_names = manifests
        .iter()
        .map(|manifest| manifest.name.as_str())
        .collect::<BTreeSet<_>>();
    for manifest in manifests {
        match lockfile
            .packages
            .iter()
            .find(|locked| locked.name == manifest.name)
        {
            Some(locked) if locked.version == manifest.version => {}
            Some(locked) => diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                manifest.name.clone(),
                ManifestDiagnosticKind::LockVersionMismatch,
                Some(format!("{} != {}", locked.version, manifest.version)),
            )),
            None => diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                manifest.name.clone(),
                ManifestDiagnosticKind::MissingLockPackage,
                Some(manifest.version.to_string()),
            )),
        }

        if let Some(locked) = lockfile
            .packages
            .iter()
            .find(|locked| locked.name == manifest.name)
            && !matches!(locked.source, LockSource::Workspace { .. })
        {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                format!("{}.source.kind", manifest.name),
                ManifestDiagnosticKind::InvalidLockSource,
                Some("registry".to_owned()),
            ));
        }

        for dependency in manifest
            .dependencies
            .iter()
            .chain(manifest.dev_dependencies.iter())
        {
            validate_manifest_dependency_against_lockfile(
                manifest,
                dependency,
                lockfile,
                &mut diagnostics,
            );
        }
    }
    for locked in &lockfile.packages {
        if matches!(locked.source, LockSource::Workspace { .. })
            && !workspace_names.contains(locked.name.as_str())
        {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                format!("{}.source.kind", locked.name),
                ManifestDiagnosticKind::InvalidLockSource,
                Some("workspace".to_owned()),
            ));
        }
    }

    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(ManifestDiagnostics::new(diagnostics))
    }
}

pub fn produce_build_plan(
    request: PlanRequest,
    workspace_packages: Vec<WorkspacePackage>,
    lockfile: Lockfile,
) -> Result<BuildPlan, ManifestDiagnostics> {
    let mut diagnostics = Vec::new();
    let workspace_by_name = collect_workspace_packages(workspace_packages, &mut diagnostics);
    let workspace_manifests = workspace_by_name
        .values()
        .map(|package| package.manifest.clone())
        .collect::<Vec<_>>();

    if let Err(errors) = validate_lockfile_for_workspace(&workspace_manifests, &lockfile) {
        diagnostics.extend(errors.into_diagnostics());
    }
    for package in workspace_by_name.values() {
        if let Some(locked) = lockfile
            .packages
            .iter()
            .find(|locked| locked.name == package.manifest.name)
            && locked.version == package.manifest.version
            && let LockSource::Workspace { path } = &locked.source
            && path != &package.member_path
        {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                format!("{}.source.path", package.manifest.name),
                ManifestDiagnosticKind::InvalidLockSource,
                Some(format!("{path} != {}", package.member_path)),
            ));
        }
    }
    validate_workspace_package_editions(&workspace_by_name, &mut diagnostics);

    let graph = build_dependency_graph(request.dependency_selection, &workspace_by_name, &lockfile);
    let Some(package_order) =
        topological_package_order(&workspace_by_name, &graph, &mut diagnostics)
    else {
        return Err(ManifestDiagnostics::new(diagnostics));
    };

    if !diagnostics.is_empty() {
        return Err(ManifestDiagnostics::new(diagnostics));
    }

    let packages = package_order
        .iter()
        .filter_map(|package_id| package_plan_for(package_id, &workspace_by_name, &lockfile))
        .collect::<Vec<_>>();
    let verifier_config = WorkspaceVerifierConfig {
        packages: packages
            .iter()
            .map(|package| PackageVerifierConfig {
                package_id: package.package_id.as_str().to_owned(),
                config: package.verifier_config.clone(),
            })
            .collect(),
    };
    let build_config = WorkspaceBuildConfig {
        packages: packages
            .iter()
            .map(|package| PackageBuildConfig {
                package_id: package.package_id.as_str().to_owned(),
                config: package.build_config.clone(),
            })
            .collect(),
    };

    Ok(BuildPlan {
        workspace_root: request.workspace_root,
        packages,
        dependency_graph: graph,
        lockfile,
        toolchain: request.toolchain,
        verifier_config,
        build_config,
    })
}

#[must_use]
pub fn is_lowercase_snake_case_package_id(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }

    let mut previous_was_underscore = false;
    for ch in chars {
        match ch {
            'a'..='z' | '0'..='9' => previous_was_underscore = false,
            '_' if !previous_was_underscore => previous_was_underscore = true,
            _ => return false,
        }
    }

    !previous_was_underscore
}

fn parse_package_manifest_from_tables(
    package_table: &Table,
    document: &Table,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> PackageManifest {
    collect_unknown_fields(
        "<package manifest>",
        "package",
        package_table,
        &[
            "name",
            "version",
            "authors",
            "license",
            "description",
            "edition",
            "toolchain",
        ],
        diagnostics,
    );

    let name = read_string(
        "<package manifest>",
        package_table,
        "package.name",
        diagnostics,
    )
    .unwrap_or_default();
    if !name.is_empty() && !is_lowercase_snake_case_package_id(&name) {
        diagnostics.push(ManifestDiagnostic::new(
            "<package manifest>",
            "package.name",
            ManifestDiagnosticKind::InvalidPackageId {
                expected: PACKAGE_ID_PATTERN,
            },
            Some(name.clone()),
        ));
    }

    let version_text = read_string(
        "<package manifest>",
        package_table,
        "package.version",
        diagnostics,
    )
    .unwrap_or_default();
    let version = parse_version_or_default(
        "<package manifest>",
        "package.version",
        &version_text,
        diagnostics,
    );

    let authors = read_optional_string_array(
        "<package manifest>",
        package_table,
        "package.authors",
        diagnostics,
    )
    .unwrap_or_default();
    let license = read_optional_string(
        "<package manifest>",
        package_table,
        "package.license",
        diagnostics,
    )
    .unwrap_or_default();
    let description = read_optional_string(
        "<package manifest>",
        package_table,
        "package.description",
        diagnostics,
    )
    .unwrap_or_default();
    let edition = read_optional_string(
        "<package manifest>",
        package_table,
        "package.edition",
        diagnostics,
    )
    .unwrap_or_else(|| CURRENT_STABLE_EDITION.to_owned());

    let toolchain_constraint = read_optional_string(
        "<package manifest>",
        package_table,
        "package.toolchain",
        diagnostics,
    )
    .and_then(|value| {
        parse_version_constraint(
            "<package manifest>",
            "package.toolchain",
            &value,
            diagnostics,
        )
    });

    let dependencies = parse_dependency_table(
        document,
        "dependencies",
        DependencyKind::Normal,
        diagnostics,
    );
    let dev_dependencies = parse_dependency_table(
        document,
        "dev-dependencies",
        DependencyKind::Dev,
        diagnostics,
    );
    validate_manifest_dependency_uniqueness(&dependencies, &dev_dependencies, diagnostics);
    let verifier = parse_verifier_config(document, diagnostics);
    let build = parse_build_config(document, diagnostics);

    PackageManifest {
        name,
        version,
        authors,
        license,
        description,
        edition: Edition::new(edition),
        toolchain_constraint,
        dependencies,
        dev_dependencies,
        verifier,
        build,
    }
}

fn parse_dependency_table(
    document: &Table,
    table_name: &str,
    kind: DependencyKind,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Vec<ManifestDependency> {
    let Some(value) = document.get(table_name) else {
        return Vec::new();
    };
    let Some(table) = value.as_table() else {
        diagnostics.push(ManifestDiagnostic::new(
            "<package manifest>",
            table_name,
            ManifestDiagnosticKind::InvalidType,
            Some(value.type_str().to_owned()),
        ));
        return Vec::new();
    };

    let mut dependencies = Vec::new();
    for (package_id, dependency_value) in table {
        if !is_lowercase_snake_case_package_id(package_id) {
            diagnostics.push(ManifestDiagnostic::new(
                "<package manifest>",
                format!("{table_name}.{package_id}"),
                ManifestDiagnosticKind::InvalidPackageId {
                    expected: PACKAGE_ID_PATTERN,
                },
                Some(package_id.clone()),
            ));
            continue;
        }

        match dependency_value {
            Value::String(version_text) => {
                if let Some(version) = parse_version_constraint(
                    "<package manifest>",
                    &format!("{table_name}.{package_id}"),
                    version_text,
                    diagnostics,
                ) {
                    dependencies.push(ManifestDependency {
                        package_id: package_id.clone(),
                        version,
                        kind,
                        features: Vec::new(),
                    });
                }
            }
            Value::Table(inline) => {
                collect_unknown_fields(
                    "<package manifest>",
                    &format!("{table_name}.{package_id}"),
                    inline,
                    &["version", "features"],
                    diagnostics,
                );
                let Some(version_text) = read_string(
                    "<package manifest>",
                    inline,
                    &format!("{table_name}.{package_id}.version"),
                    diagnostics,
                ) else {
                    continue;
                };
                let Some(version) = parse_version_constraint(
                    "<package manifest>",
                    &format!("{table_name}.{package_id}.version"),
                    &version_text,
                    diagnostics,
                ) else {
                    continue;
                };
                let features = read_optional_string_array(
                    "<package manifest>",
                    inline,
                    &format!("{table_name}.{package_id}.features"),
                    diagnostics,
                )
                .unwrap_or_default();
                let features = validate_features(
                    &format!("{table_name}.{package_id}.features"),
                    features,
                    diagnostics,
                );
                dependencies.push(ManifestDependency {
                    package_id: package_id.clone(),
                    version,
                    kind,
                    features,
                });
            }
            _ => diagnostics.push(ManifestDiagnostic::new(
                "<package manifest>",
                format!("{table_name}.{package_id}"),
                ManifestDiagnosticKind::InvalidType,
                Some(dependency_value.type_str().to_owned()),
            )),
        }
    }

    dependencies.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.package_id.cmp(&right.package_id))
            .then_with(|| left.features.cmp(&right.features))
    });
    dependencies
}

fn validate_manifest_dependency_uniqueness(
    dependencies: &[ManifestDependency],
    dev_dependencies: &[ManifestDependency],
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    let mut seen = BTreeMap::<&str, DependencyKind>::new();
    for dependency in dependencies.iter().chain(dev_dependencies.iter()) {
        if let Some(previous_kind) = seen.insert(dependency.package_id.as_str(), dependency.kind) {
            diagnostics.push(ManifestDiagnostic::new(
                "<package manifest>",
                format!(
                    "{}.{}",
                    dependency_table_name(dependency.kind),
                    dependency.package_id
                ),
                ManifestDiagnosticKind::DuplicateDependency,
                Some(format!(
                    "{} also appears in {}",
                    dependency.package_id,
                    dependency_table_name(previous_kind)
                )),
            ));
        }
    }
}

fn dependency_table_name(kind: DependencyKind) -> &'static str {
    match kind {
        DependencyKind::Normal => "dependencies",
        DependencyKind::Dev => "dev-dependencies",
    }
}

fn parse_verifier_config(
    document: &Table,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> VerifierConfig {
    let Some(value) = document.get("verifier") else {
        return VerifierConfig::default();
    };
    let Some(table) = value.as_table() else {
        diagnostics.push(ManifestDiagnostic::new(
            "<package manifest>",
            "verifier",
            ManifestDiagnosticKind::InvalidType,
            Some(value.type_str().to_owned()),
        ));
        return VerifierConfig::default();
    };
    collect_unknown_fields(
        "<package manifest>",
        "verifier",
        table,
        &[
            "max_axioms",
            "atp_timeout",
            "default_solver",
            "computation_replay",
            "require_kernel_certificates",
        ],
        diagnostics,
    );

    let default = VerifierConfig::default();
    VerifierConfig {
        max_axioms: read_optional_u32(
            "<package manifest>",
            table,
            "verifier.max_axioms",
            diagnostics,
        )
        .unwrap_or(default.max_axioms),
        atp_timeout: read_optional_u32(
            "<package manifest>",
            table,
            "verifier.atp_timeout",
            diagnostics,
        )
        .unwrap_or(default.atp_timeout),
        default_solver: read_solver(table, diagnostics).unwrap_or(default.default_solver),
        computation_replay: read_optional_bool(
            "<package manifest>",
            table,
            "verifier.computation_replay",
            diagnostics,
        )
        .unwrap_or(default.computation_replay),
        require_kernel_certificates: read_optional_bool(
            "<package manifest>",
            table,
            "verifier.require_kernel_certificates",
            diagnostics,
        )
        .unwrap_or(default.require_kernel_certificates),
    }
}

fn parse_build_config(document: &Table, diagnostics: &mut Vec<ManifestDiagnostic>) -> BuildConfig {
    let Some(value) = document.get("build") else {
        return BuildConfig::default();
    };
    let Some(table) = value.as_table() else {
        diagnostics.push(ManifestDiagnostic::new(
            "<package manifest>",
            "build",
            ManifestDiagnosticKind::InvalidType,
            Some(value.type_str().to_owned()),
        ));
        return BuildConfig::default();
    };
    collect_unknown_fields(
        "<package manifest>",
        "build",
        table,
        &["incremental", "cache_dir", "artifact_dir"],
        diagnostics,
    );

    let default = BuildConfig::default();
    let cache_dir =
        read_optional_string("<package manifest>", table, "build.cache_dir", diagnostics)
            .unwrap_or(default.cache_dir);
    let artifact_dir = read_optional_string(
        "<package manifest>",
        table,
        "build.artifact_dir",
        diagnostics,
    )
    .unwrap_or(default.artifact_dir);
    validate_relative_path(
        "<package manifest>",
        "build.cache_dir",
        &cache_dir,
        ManifestDiagnosticKind::InvalidBuildPath,
        diagnostics,
    );
    validate_relative_path(
        "<package manifest>",
        "build.artifact_dir",
        &artifact_dir,
        ManifestDiagnosticKind::InvalidBuildPath,
        diagnostics,
    );

    BuildConfig {
        incremental: read_optional_bool(
            "<package manifest>",
            table,
            "build.incremental",
            diagnostics,
        )
        .unwrap_or(default.incremental),
        cache_dir,
        artifact_dir,
    }
}

fn parse_locked_packages(
    document: &Table,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Vec<LockedPackage> {
    let Some(value) = document.get("package") else {
        diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            "package",
            ManifestDiagnosticKind::MissingField,
            None,
        ));
        return Vec::new();
    };
    let Some(package_entries) = value.as_array() else {
        diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            "package",
            ManifestDiagnosticKind::InvalidType,
            Some(value.type_str().to_owned()),
        ));
        return Vec::new();
    };

    let mut packages = Vec::new();
    for (index, entry) in package_entries.iter().enumerate() {
        let key_prefix = format!("package[{index}]");
        let Some(table) = entry.as_table() else {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                key_prefix,
                ManifestDiagnosticKind::InvalidType,
                Some(entry.type_str().to_owned()),
            ));
            continue;
        };
        collect_unknown_fields(
            "<lockfile>",
            &key_prefix,
            table,
            &["name", "version", "source", "dependencies"],
            diagnostics,
        );

        let name = read_string(
            "<lockfile>",
            table,
            &format!("{key_prefix}.name"),
            diagnostics,
        )
        .unwrap_or_default();
        if !name.is_empty() && !is_lowercase_snake_case_package_id(&name) {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                format!("{key_prefix}.name"),
                ManifestDiagnosticKind::InvalidPackageId {
                    expected: PACKAGE_ID_PATTERN,
                },
                Some(name.clone()),
            ));
        }
        let version_text = read_string(
            "<lockfile>",
            table,
            &format!("{key_prefix}.version"),
            diagnostics,
        )
        .unwrap_or_default();
        let version = parse_version_or_default(
            "<lockfile>",
            &format!("{key_prefix}.version"),
            &version_text,
            diagnostics,
        );
        let source = parse_lock_source(table, &key_prefix, diagnostics);
        let dependencies = parse_locked_dependencies(table, &key_prefix, diagnostics);
        packages.push(LockedPackage {
            name,
            version,
            source,
            dependencies,
        });
    }

    packages.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.version.cmp(&right.version))
            .then_with(|| {
                lock_source_sort_key(&left.source).cmp(&lock_source_sort_key(&right.source))
            })
    });
    packages
}

fn parse_lock_source(
    table: &Table,
    key_prefix: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> LockSource {
    let Some(value) = table.get("source") else {
        diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            format!("{key_prefix}.source"),
            ManifestDiagnosticKind::MissingField,
            None,
        ));
        return LockSource::Workspace {
            path: String::new(),
        };
    };
    let Some(source_table) = value.as_table() else {
        diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            format!("{key_prefix}.source"),
            ManifestDiagnosticKind::InvalidType,
            Some(value.type_str().to_owned()),
        ));
        return LockSource::Workspace {
            path: String::new(),
        };
    };

    collect_unknown_fields(
        "<lockfile>",
        &format!("{key_prefix}.source"),
        source_table,
        &["kind", "path", "registry", "checksum"],
        diagnostics,
    );
    let kind = read_string(
        "<lockfile>",
        source_table,
        &format!("{key_prefix}.source.kind"),
        diagnostics,
    )
    .unwrap_or_default();

    match kind.as_str() {
        "workspace" => {
            let path = read_string(
                "<lockfile>",
                source_table,
                &format!("{key_prefix}.source.path"),
                diagnostics,
            )
            .unwrap_or_default();
            validate_relative_path_allow_root(
                "<lockfile>",
                &format!("{key_prefix}.source.path"),
                &path,
                ManifestDiagnosticKind::InvalidWorkspaceMemberPath,
                diagnostics,
            );
            LockSource::Workspace { path }
        }
        "registry" => {
            let registry = read_string(
                "<lockfile>",
                source_table,
                &format!("{key_prefix}.source.registry"),
                diagnostics,
            )
            .unwrap_or_default();
            let checksum = read_string(
                "<lockfile>",
                source_table,
                &format!("{key_prefix}.source.checksum"),
                diagnostics,
            )
            .unwrap_or_default();
            LockSource::Registry { registry, checksum }
        }
        _ => {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                format!("{key_prefix}.source.kind"),
                ManifestDiagnosticKind::InvalidLockSource,
                Some(kind),
            ));
            LockSource::Workspace {
                path: String::new(),
            }
        }
    }
}

fn parse_locked_dependencies(
    table: &Table,
    key_prefix: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Vec<LockedDependency> {
    let Some(value) = table.get("dependencies") else {
        diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            format!("{key_prefix}.dependencies"),
            ManifestDiagnosticKind::MissingField,
            None,
        ));
        return Vec::new();
    };
    let Some(entries) = value.as_array() else {
        diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            format!("{key_prefix}.dependencies"),
            ManifestDiagnosticKind::InvalidType,
            Some(value.type_str().to_owned()),
        ));
        return Vec::new();
    };

    let mut dependencies = Vec::new();
    for (index, dependency) in entries.iter().enumerate() {
        let dependency_key = format!("{key_prefix}.dependencies[{index}]");
        let Some(dependency_table) = dependency.as_table() else {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                dependency_key,
                ManifestDiagnosticKind::InvalidType,
                Some(dependency.type_str().to_owned()),
            ));
            continue;
        };
        collect_unknown_fields(
            "<lockfile>",
            &dependency_key,
            dependency_table,
            &["name", "version"],
            diagnostics,
        );
        let name = read_string(
            "<lockfile>",
            dependency_table,
            &format!("{dependency_key}.name"),
            diagnostics,
        )
        .unwrap_or_default();
        if !name.is_empty() && !is_lowercase_snake_case_package_id(&name) {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                format!("{dependency_key}.name"),
                ManifestDiagnosticKind::InvalidPackageId {
                    expected: PACKAGE_ID_PATTERN,
                },
                Some(name.clone()),
            ));
        }
        let version_text = read_string(
            "<lockfile>",
            dependency_table,
            &format!("{dependency_key}.version"),
            diagnostics,
        )
        .unwrap_or_default();
        let version = parse_version_or_default(
            "<lockfile>",
            &format!("{dependency_key}.version"),
            &version_text,
            diagnostics,
        );
        dependencies.push(LockedDependency { name, version });
    }
    dependencies.sort_by(|left, right| left.name.cmp(&right.name));
    validate_locked_dependency_uniqueness(key_prefix, &dependencies, diagnostics);
    dependencies
}

fn validate_locked_dependency_uniqueness(
    key_prefix: &str,
    dependencies: &[LockedDependency],
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    let mut seen = BTreeSet::new();
    for dependency in dependencies {
        if !seen.insert(dependency.name.as_str()) {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                format!("{key_prefix}.dependencies.{}", dependency.name),
                ManifestDiagnosticKind::DuplicateDependency,
                Some(dependency.version.to_string()),
            ));
        }
    }
}

fn validate_locked_package_uniqueness(
    packages: &[LockedPackage],
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    let mut seen = BTreeSet::new();
    for package in packages {
        if packages
            .iter()
            .filter(|candidate| candidate.name == package.name)
            .count()
            > 1
            && seen.insert((
                package.name.clone(),
                package.version.clone(),
                lock_source_sort_key(&package.source),
            ))
        {
            diagnostics.push(ManifestDiagnostic::new(
                "<lockfile>",
                package.name.clone(),
                ManifestDiagnosticKind::DuplicateLockPackage,
                Some(package.version.to_string()),
            ));
        }
    }
}

fn validate_locked_dependency_targets(
    packages: &[LockedPackage],
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    let locked_names = packages
        .iter()
        .map(|package| package.name.as_str())
        .collect::<BTreeSet<_>>();
    for package in packages {
        for dependency in &package.dependencies {
            let locked_dependency = packages
                .iter()
                .find(|locked| locked.name == dependency.name);
            if !locked_names.contains(dependency.name.as_str()) {
                diagnostics.push(ManifestDiagnostic::new(
                    "<lockfile>",
                    format!("{}.dependencies.{}", package.name, dependency.name),
                    ManifestDiagnosticKind::UnknownLockedDependency,
                    Some(dependency.version.to_string()),
                ));
            } else if locked_dependency.is_some_and(|locked| locked.version != dependency.version) {
                diagnostics.push(ManifestDiagnostic::new(
                    "<lockfile>",
                    format!("{}.dependencies.{}", package.name, dependency.name),
                    ManifestDiagnosticKind::LockVersionMismatch,
                    Some(dependency.version.to_string()),
                ));
            }
        }
    }
}

fn collect_workspace_packages(
    workspace_packages: Vec<WorkspacePackage>,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> BTreeMap<String, WorkspacePackage> {
    let mut packages = BTreeMap::new();
    for package in workspace_packages {
        let package_name = package.manifest.name.clone();
        if !(package.member_path == "." || relative_path_is_valid(&package.member_path)) {
            diagnostics.push(ManifestDiagnostic::new(
                "<workspace package>",
                format!("{package_name}.member_path"),
                ManifestDiagnosticKind::InvalidWorkspaceMemberPath,
                Some(package.member_path.clone()),
            ));
            continue;
        }
        if packages.insert(package_name.clone(), package).is_some() {
            diagnostics.push(ManifestDiagnostic::new(
                "<workspace manifest>",
                package_name.clone(),
                ManifestDiagnosticKind::DuplicatePackageId,
                Some(package_name),
            ));
        }
    }
    packages
}

fn validate_workspace_package_editions(
    packages: &BTreeMap<String, WorkspacePackage>,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    for package in packages.values() {
        if package.manifest.edition.as_str() != CURRENT_STABLE_EDITION {
            diagnostics.push(ManifestDiagnostic::new(
                "<package manifest>",
                format!("{}.package.edition", package.manifest.name),
                ManifestDiagnosticKind::UnsupportedEdition,
                Some(package.manifest.edition.as_str().to_owned()),
            ));
        }
    }
}

fn build_dependency_graph(
    selection: DependencySelection,
    workspace_by_name: &BTreeMap<String, WorkspacePackage>,
    lockfile: &Lockfile,
) -> DependencyGraph {
    let mut edges = Vec::new();
    let mut active_nodes = workspace_by_name.keys().cloned().collect::<BTreeSet<_>>();
    for package in workspace_by_name.values() {
        for dependency in active_manifest_dependencies(&package.manifest, selection) {
            if let Some(locked) = lockfile
                .packages
                .iter()
                .find(|locked| locked.name == dependency.package_id)
                && dependency.version.matches(&locked.version)
            {
                active_nodes.insert(locked.name.clone());
                edges.push(DependencyEdge {
                    dependent: package.manifest.name.clone(),
                    dependency: dependency.package_id.clone(),
                    kind: dependency.kind,
                });
            }
        }
    }

    let mut pending = active_nodes.iter().cloned().collect::<BTreeSet<_>>();
    let mut processed = BTreeSet::new();
    while let Some(package_id) = pending.pop_first() {
        if !processed.insert(package_id.clone()) {
            continue;
        }
        if workspace_by_name.contains_key(&package_id) {
            continue;
        }
        if let Some(locked) = lockfile
            .packages
            .iter()
            .find(|locked| locked.name == package_id)
        {
            for dependency in &locked.dependencies {
                if active_nodes.insert(dependency.name.clone()) {
                    pending.insert(dependency.name.clone());
                }
                edges.push(DependencyEdge {
                    dependent: locked.name.clone(),
                    dependency: dependency.name.clone(),
                    kind: DependencyKind::Normal,
                });
            }
        }
    }

    edges.sort_by(|left, right| {
        left.dependent
            .cmp(&right.dependent)
            .then_with(|| left.dependency.cmp(&right.dependency))
            .then_with(|| left.kind.cmp(&right.kind))
    });
    DependencyGraph { edges }
}

fn topological_package_order(
    workspace_by_name: &BTreeMap<String, WorkspacePackage>,
    graph: &DependencyGraph,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<Vec<String>> {
    let mut nodes = workspace_by_name.keys().cloned().collect::<BTreeSet<_>>();
    for edge in &graph.edges {
        nodes.insert(edge.dependent.clone());
        nodes.insert(edge.dependency.clone());
    }

    let mut remaining_dependencies = nodes
        .iter()
        .map(|node| {
            (
                node.clone(),
                graph
                    .edges
                    .iter()
                    .filter(|edge| edge.dependent == *node)
                    .map(|edge| edge.dependency.clone())
                    .collect::<BTreeSet<_>>(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut reverse_edges = BTreeMap::<String, BTreeSet<String>>::new();
    for edge in &graph.edges {
        reverse_edges
            .entry(edge.dependency.clone())
            .or_default()
            .insert(edge.dependent.clone());
    }
    let mut ready = remaining_dependencies
        .iter()
        .filter(|(_, dependencies)| dependencies.is_empty())
        .map(|(node, _)| node.clone())
        .collect::<BTreeSet<_>>();
    let mut order = Vec::new();

    while let Some(node) = ready.pop_first() {
        order.push(node.clone());
        if let Some(dependents) = reverse_edges.get(&node) {
            for dependent in dependents {
                if let Some(dependencies) = remaining_dependencies.get_mut(dependent) {
                    dependencies.remove(&node);
                    if dependencies.is_empty() {
                        ready.insert(dependent.clone());
                    }
                }
            }
        }
    }
    if order.len() == nodes.len() {
        Some(order)
    } else {
        let ordered = order.iter().cloned().collect::<BTreeSet<_>>();
        let blocked = nodes.difference(&ordered).cloned().collect::<Vec<_>>();
        diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            blocked.first().cloned().unwrap_or_default(),
            ManifestDiagnosticKind::DependencyCycle,
            Some(blocked.join(" -> ")),
        ));
        None
    }
}

fn package_plan_for(
    package_id: &str,
    workspace_by_name: &BTreeMap<String, WorkspacePackage>,
    lockfile: &Lockfile,
) -> Option<PackagePlan> {
    let locked = lockfile
        .packages
        .iter()
        .find(|locked| locked.name == package_id)?;
    if let Some(workspace_package) = workspace_by_name.get(package_id) {
        return Some(workspace_package_plan(workspace_package, locked, lockfile));
    }

    Some(locked_package_plan(locked))
}

fn workspace_package_plan(
    workspace_package: &WorkspacePackage,
    _locked: &LockedPackage,
    lockfile: &Lockfile,
) -> PackagePlan {
    let root = workspace_package.member_path.clone();
    let source_root = source_root_for_member(&root);
    let manifest_path = manifest_path_for_member(&root);
    PackagePlan {
        package_id: workspace_package.manifest.package_id(),
        version: workspace_package.manifest.version.clone(),
        source: PackagePlanSource::Workspace {
            root,
            source_root,
            manifest_path,
        },
        edition: workspace_package.manifest.edition.clone(),
        toolchain_constraint: workspace_package.manifest.toolchain_constraint.clone(),
        dependencies: all_manifest_dependencies(&workspace_package.manifest)
            .into_iter()
            .filter_map(|dependency| resolved_manifest_dependency(dependency, lockfile))
            .collect(),
        verifier_config: workspace_package.manifest.verifier.clone(),
        build_config: workspace_package.manifest.build.clone(),
    }
}

fn locked_package_plan(locked: &LockedPackage) -> PackagePlan {
    let source = match &locked.source {
        LockSource::Workspace { path } => PackagePlanSource::Workspace {
            root: path.clone(),
            source_root: source_root_for_member(path),
            manifest_path: manifest_path_for_member(path),
        },
        LockSource::Registry { registry, checksum } => PackagePlanSource::Registry {
            registry: registry.clone(),
            checksum: checksum.clone(),
        },
    };
    PackagePlan {
        package_id: PackageId::new(locked.name.clone()),
        version: locked.version.clone(),
        source,
        edition: Edition::new(CURRENT_STABLE_EDITION),
        toolchain_constraint: None,
        dependencies: locked
            .dependencies
            .iter()
            .map(|dependency| ResolvedPackageDependency {
                package_id: dependency.name.clone(),
                requested: VersionConstraint::Exact(dependency.version.clone()),
                resolved: dependency.version.clone(),
                kind: DependencyKind::Normal,
                features: Vec::new(),
            })
            .collect(),
        verifier_config: VerifierConfig::default(),
        build_config: BuildConfig::default(),
    }
}

fn active_manifest_dependencies(
    manifest: &PackageManifest,
    selection: DependencySelection,
) -> Vec<&ManifestDependency> {
    let mut dependencies = manifest.dependencies.iter().collect::<Vec<_>>();
    if selection == DependencySelection::NormalAndDev {
        dependencies.extend(manifest.dev_dependencies.iter());
    }
    dependencies
}

fn all_manifest_dependencies(manifest: &PackageManifest) -> Vec<&ManifestDependency> {
    manifest
        .dependencies
        .iter()
        .chain(manifest.dev_dependencies.iter())
        .collect()
}

fn resolved_manifest_dependency(
    dependency: &ManifestDependency,
    lockfile: &Lockfile,
) -> Option<ResolvedPackageDependency> {
    let locked = lockfile
        .packages
        .iter()
        .find(|locked| locked.name == dependency.package_id)?;
    Some(ResolvedPackageDependency {
        package_id: dependency.package_id.clone(),
        requested: dependency.version.clone(),
        resolved: locked.version.clone(),
        kind: dependency.kind,
        features: dependency.features.clone(),
    })
}

fn source_root_for_member(member: &str) -> String {
    if member == "." {
        "src".to_owned()
    } else {
        format!("{member}/src")
    }
}

fn manifest_path_for_member(member: &str) -> String {
    if member == "." {
        "mizar.pkg".to_owned()
    } else {
        format!("{member}/mizar.pkg")
    }
}

fn validate_workspace_members(
    members: Vec<String>,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Vec<String> {
    let mut accepted = Vec::new();
    let mut seen = BTreeSet::new();

    for member in members {
        let valid = member == "." || relative_path_is_valid(&member);
        if !valid {
            diagnostics.push(ManifestDiagnostic::new(
                "<workspace manifest>",
                "workspace.members",
                ManifestDiagnosticKind::InvalidWorkspaceMemberPath,
                Some(member.clone()),
            ));
            continue;
        }
        if !seen.insert(member.clone()) {
            diagnostics.push(ManifestDiagnostic::new(
                "<workspace manifest>",
                "workspace.members",
                ManifestDiagnosticKind::DuplicateWorkspaceMember,
                Some(member.clone()),
            ));
            continue;
        }
        accepted.push(member);
    }

    accepted.sort();
    accepted
}

fn validate_features(
    key: &str,
    mut features: Vec<String>,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Vec<String> {
    features.sort();
    let mut previous: Option<&str> = None;
    for feature in &features {
        if previous == Some(feature.as_str()) {
            diagnostics.push(ManifestDiagnostic::new(
                "<package manifest>",
                key,
                ManifestDiagnosticKind::DuplicateFeature,
                Some(feature.clone()),
            ));
        }
        previous = Some(feature);
    }
    features.dedup();
    features
}

fn parse_version_constraint(
    path: &str,
    key: &str,
    value: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<VersionConstraint> {
    let value = value.trim();
    if let Some(version) = value.strip_prefix('^') {
        return parse_partial_version(path, key, version, diagnostics)
            .map(VersionConstraint::Caret);
    }
    if let Some(version) = value.strip_prefix('~') {
        return parse_partial_version(path, key, version, diagnostics)
            .map(VersionConstraint::Tilde);
    }
    if comparator_starts(value) {
        let mut comparators = Vec::new();
        for part in value.split(',') {
            let comparator = parse_comparator(path, key, part.trim(), diagnostics)?;
            comparators.push(comparator);
        }
        return Some(VersionConstraint::Range(comparators));
    }
    parse_version(
        path,
        key,
        value,
        ManifestDiagnosticKind::InvalidVersionConstraint,
        diagnostics,
    )
    .map(VersionConstraint::Exact)
}

fn comparator_starts(value: &str) -> bool {
    value.starts_with('>') || value.starts_with('<')
}

fn parse_comparator(
    path: &str,
    key: &str,
    value: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<VersionComparator> {
    let (op, version_text) = if let Some(version) = value.strip_prefix(">=") {
        (VersionComparison::GreaterEqual, version)
    } else if let Some(version) = value.strip_prefix("<=") {
        (VersionComparison::LessEqual, version)
    } else if let Some(version) = value.strip_prefix('>') {
        (VersionComparison::Greater, version)
    } else if let Some(version) = value.strip_prefix('<') {
        (VersionComparison::Less, version)
    } else {
        diagnostics.push(ManifestDiagnostic::new(
            path,
            key,
            ManifestDiagnosticKind::InvalidVersionConstraint,
            Some(value.to_owned()),
        ));
        return None;
    };
    parse_partial_version(path, key, version_text.trim(), diagnostics)
        .map(|version| VersionComparator { op, version })
}

fn parse_partial_version(
    path: &str,
    key: &str,
    value: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<Version> {
    let dot_count = value.chars().filter(|ch| *ch == '.').count();
    let normalized = match dot_count {
        0 => format!("{value}.0.0"),
        1 => format!("{value}.0"),
        _ => value.to_owned(),
    };
    parse_version(
        path,
        key,
        &normalized,
        ManifestDiagnosticKind::InvalidVersionConstraint,
        diagnostics,
    )
}

fn parse_version_or_default(
    path: &str,
    key: &str,
    value: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Version {
    parse_version(
        path,
        key,
        value,
        ManifestDiagnosticKind::InvalidVersion,
        diagnostics,
    )
    .unwrap_or_else(|| Version::new(0, 0, 0))
}

fn parse_version(
    path: &str,
    key: &str,
    value: &str,
    kind: ManifestDiagnosticKind,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<Version> {
    match Version::parse(value) {
        Ok(version) => Some(version),
        Err(_) => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                kind,
                Some(value.to_owned()),
            ));
            None
        }
    }
}

fn parse_toml_document(path: &str, input: &str) -> Result<Table, ManifestDiagnostics> {
    match input.parse::<Value>() {
        Ok(Value::Table(table)) => Ok(table),
        Ok(value) => Err(ManifestDiagnostics::new(vec![ManifestDiagnostic::new(
            path,
            "",
            ManifestDiagnosticKind::InvalidType,
            Some(value.type_str().to_owned()),
        )])),
        Err(error) => Err(ManifestDiagnostics::new(vec![ManifestDiagnostic::new(
            path,
            "",
            ManifestDiagnosticKind::InvalidToml,
            Some(error.to_string()),
        )])),
    }
}

fn required_table<'a>(
    path: &str,
    table: &'a Table,
    key: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<&'a Table> {
    match table.get(key) {
        Some(Value::Table(value)) => Some(value),
        Some(value) => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::InvalidType,
                Some(value.type_str().to_owned()),
            ));
            None
        }
        None => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::MissingField,
                None,
            ));
            None
        }
    }
}

fn collect_unknown_fields(
    path: &str,
    key_prefix: &str,
    table: &Table,
    allowed: &[&str],
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    for key in table.keys() {
        if !allowed.contains(&key.as_str()) {
            let full_key = if key_prefix.is_empty() {
                key.clone()
            } else {
                format!("{key_prefix}.{key}")
            };
            diagnostics.push(ManifestDiagnostic::new(
                path,
                full_key,
                ManifestDiagnosticKind::UnknownField,
                None,
            ));
        }
    }
}

fn read_string(
    path: &str,
    table: &Table,
    key: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<String> {
    read_optional_string(path, table, key, diagnostics).or_else(|| {
        diagnostics.push(ManifestDiagnostic::new(
            path,
            key,
            ManifestDiagnosticKind::MissingField,
            None,
        ));
        None
    })
}

fn read_optional_string(
    path: &str,
    table: &Table,
    key: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<String> {
    let field = key.rsplit('.').next().expect("manifest key is non-empty");
    match table.get(field) {
        Some(Value::String(value)) => Some(value.clone()),
        Some(value) => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::InvalidType,
                Some(value.type_str().to_owned()),
            ));
            None
        }
        None => None,
    }
}

fn read_string_array(
    path: &str,
    table: &Table,
    key: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<Vec<String>> {
    read_optional_string_array(path, table, key, diagnostics).or_else(|| {
        diagnostics.push(ManifestDiagnostic::new(
            path,
            key,
            ManifestDiagnosticKind::MissingField,
            None,
        ));
        None
    })
}

fn read_optional_string_array(
    path: &str,
    table: &Table,
    key: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<Vec<String>> {
    let field = key.rsplit('.').next().expect("manifest key is non-empty");
    match table.get(field) {
        Some(Value::Array(values)) => {
            let mut strings = Vec::new();
            for (index, value) in values.iter().enumerate() {
                if let Some(text) = value.as_str() {
                    strings.push(text.to_owned());
                } else {
                    diagnostics.push(ManifestDiagnostic::new(
                        path,
                        format!("{key}[{index}]"),
                        ManifestDiagnosticKind::InvalidType,
                        Some(value.type_str().to_owned()),
                    ));
                }
            }
            Some(strings)
        }
        Some(value) => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::InvalidType,
                Some(value.type_str().to_owned()),
            ));
            None
        }
        None => None,
    }
}

fn read_u64(
    path: &str,
    table: &Table,
    key: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<u64> {
    let field = key.rsplit('.').next().expect("manifest key is non-empty");
    match table.get(field) {
        Some(Value::Integer(value)) => u64::try_from(*value).ok().or_else(|| {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::InvalidType,
                Some(value.to_string()),
            ));
            None
        }),
        Some(value) => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::InvalidType,
                Some(value.type_str().to_owned()),
            ));
            None
        }
        None => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::MissingField,
                None,
            ));
            None
        }
    }
}

fn read_optional_u32(
    path: &str,
    table: &Table,
    key: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<u32> {
    let field = key.rsplit('.').next().expect("manifest key is non-empty");
    match table.get(field) {
        Some(Value::Integer(value)) => u32::try_from(*value).ok().or_else(|| {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::InvalidType,
                Some(value.to_string()),
            ));
            None
        }),
        Some(value) => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::InvalidType,
                Some(value.type_str().to_owned()),
            ));
            None
        }
        None => None,
    }
}

fn read_optional_bool(
    path: &str,
    table: &Table,
    key: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Option<bool> {
    let field = key.rsplit('.').next().expect("manifest key is non-empty");
    match table.get(field) {
        Some(Value::Boolean(value)) => Some(*value),
        Some(value) => {
            diagnostics.push(ManifestDiagnostic::new(
                path,
                key,
                ManifestDiagnosticKind::InvalidType,
                Some(value.type_str().to_owned()),
            ));
            None
        }
        None => None,
    }
}

fn read_solver(table: &Table, diagnostics: &mut Vec<ManifestDiagnostic>) -> Option<Solver> {
    let solver = read_optional_string(
        "<package manifest>",
        table,
        "verifier.default_solver",
        diagnostics,
    )?;
    match solver.as_str() {
        "auto" => Some(Solver::Auto),
        "vampire" => Some(Solver::Vampire),
        "e" => Some(Solver::E),
        "cvc5" => Some(Solver::Cvc5),
        "z3" => Some(Solver::Z3),
        _ => {
            diagnostics.push(ManifestDiagnostic::new(
                "<package manifest>",
                "verifier.default_solver",
                ManifestDiagnosticKind::InvalidSolver,
                Some(solver),
            ));
            None
        }
    }
}

fn validate_relative_path(
    path: &str,
    key: &str,
    value: &str,
    kind: ManifestDiagnosticKind,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    if !relative_path_is_valid(value) {
        diagnostics.push(ManifestDiagnostic::new(
            path,
            key,
            kind,
            Some(value.to_owned()),
        ));
    }
}

fn validate_relative_path_allow_root(
    path: &str,
    key: &str,
    value: &str,
    kind: ManifestDiagnosticKind,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    if value != "." && !relative_path_is_valid(value) {
        diagnostics.push(ManifestDiagnostic::new(
            path,
            key,
            kind,
            Some(value.to_owned()),
        ));
    }
}

fn relative_path_is_valid(value: &str) -> bool {
    if value.is_empty()
        || value.starts_with('/')
        || value.contains('\\')
        || value.contains(':')
        || value.contains("//")
    {
        return false;
    }
    value
        .split('/')
        .all(|component| !component.is_empty() && component != "." && component != "..")
}

fn lock_source_sort_key(source: &LockSource) -> String {
    match source {
        LockSource::Workspace { path } => format!("workspace:{path}"),
        LockSource::Registry { registry, checksum } => format!("registry:{registry}:{checksum}"),
    }
}

fn validate_manifest_dependency_against_lockfile(
    manifest: &PackageManifest,
    dependency: &ManifestDependency,
    lockfile: &Lockfile,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) {
    match lockfile
        .packages
        .iter()
        .find(|locked| locked.name == dependency.package_id)
    {
        Some(locked) if dependency.version.matches(&locked.version) => {}
        Some(locked) => diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            format!("{}.dependencies.{}", manifest.name, dependency.package_id),
            ManifestDiagnosticKind::InvalidDependencyVersion,
            Some(format!(
                "{} does not satisfy {:?}",
                locked.version, dependency.version
            )),
        )),
        None => diagnostics.push(ManifestDiagnostic::new(
            "<lockfile>",
            format!("{}.dependencies.{}", manifest.name, dependency.package_id),
            ManifestDiagnosticKind::MissingLockPackage,
            None,
        )),
    }
}

impl VersionConstraint {
    fn matches(&self, version: &Version) -> bool {
        match self {
            Self::Exact(exact) => version == exact,
            Self::Caret(base) => {
                version >= base
                    && match upper_bound_caret(base) {
                        Some(upper) => version < &upper,
                        None => {
                            version.major == base.major
                                && (base.major > 0 || version.minor == base.minor)
                        }
                    }
            }
            Self::Tilde(base) => {
                version >= base
                    && match base.minor.checked_add(1) {
                        Some(minor) => version < &Version::new(base.major, minor, 0),
                        None => version.major == base.major,
                    }
            }
            Self::Range(comparators) => comparators
                .iter()
                .all(|comparator| comparator.matches(version)),
        }
    }
}

impl VersionComparator {
    fn matches(&self, version: &Version) -> bool {
        match self.op {
            VersionComparison::Greater => version > &self.version,
            VersionComparison::GreaterEqual => version >= &self.version,
            VersionComparison::Less => version < &self.version,
            VersionComparison::LessEqual => version <= &self.version,
        }
    }
}

fn upper_bound_caret(base: &Version) -> Option<Version> {
    if base.major > 0 {
        base.major
            .checked_add(1)
            .map(|major| Version::new(major, 0, 0))
    } else if base.minor > 0 {
        base.minor
            .checked_add(1)
            .map(|minor| Version::new(0, minor, 0))
    } else {
        base.patch
            .checked_add(1)
            .map(|patch| Version::new(0, 0, patch))
    }
}

fn finish_with_diagnostics<T>(
    value: T,
    diagnostics: Vec<ManifestDiagnostic>,
) -> Result<T, ManifestDiagnostics> {
    if diagnostics.is_empty() {
        Ok(value)
    } else {
        Err(ManifestDiagnostics::new(diagnostics))
    }
}

fn sort_diagnostics(diagnostics: &mut [ManifestDiagnostic]) {
    diagnostics.sort_by(|left, right| {
        left.location
            .path
            .cmp(&right.location.path)
            .then_with(|| left.location.key.cmp(&right.location.key))
            .then_with(|| diagnostic_rank(&left.kind).cmp(&diagnostic_rank(&right.kind)))
            .then_with(|| left.value.cmp(&right.value))
    });
}

fn diagnostic_rank(kind: &ManifestDiagnosticKind) -> u8 {
    match kind {
        ManifestDiagnosticKind::InvalidToml => 0,
        ManifestDiagnosticKind::MissingField => 1,
        ManifestDiagnosticKind::UnknownField => 2,
        ManifestDiagnosticKind::InvalidType => 3,
        ManifestDiagnosticKind::InvalidPackageId { .. } => 4,
        ManifestDiagnosticKind::InvalidVersion => 5,
        ManifestDiagnosticKind::InvalidVersionConstraint => 6,
        ManifestDiagnosticKind::InvalidWorkspaceMemberPath => 7,
        ManifestDiagnosticKind::DuplicateWorkspaceMember => 8,
        ManifestDiagnosticKind::InvalidBuildPath => 9,
        ManifestDiagnosticKind::InvalidSolver => 10,
        ManifestDiagnosticKind::InvalidLockfileSchema => 11,
        ManifestDiagnosticKind::DuplicateLockPackage => 12,
        ManifestDiagnosticKind::DuplicateDependency => 13,
        ManifestDiagnosticKind::MissingLockPackage => 14,
        ManifestDiagnosticKind::LockVersionMismatch => 15,
        ManifestDiagnosticKind::UnknownLockedDependency => 16,
        ManifestDiagnosticKind::InvalidLockSource => 17,
        ManifestDiagnosticKind::InvalidDependencyVersion => 18,
        ManifestDiagnosticKind::DuplicatePackageId => 19,
        ManifestDiagnosticKind::UnsupportedEdition => 20,
        ManifestDiagnosticKind::DependencyCycle => 21,
        ManifestDiagnosticKind::DuplicateFeature => 22,
    }
}

impl fmt::Display for ManifestDiagnostics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, diagnostic) in self.diagnostics.iter().enumerate() {
            if index > 0 {
                writeln!(f)?;
            }
            write!(f, "{diagnostic}")?;
        }
        Ok(())
    }
}

impl Error for ManifestDiagnostics {}

impl fmt::Display for ManifestDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.location, self.kind)?;
        if let Some(value) = &self.value {
            write!(f, " `{value}`")?;
        }
        Ok(())
    }
}

impl fmt::Display for DiagnosticLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.key.is_empty() {
            f.write_str(&self.path)
        } else {
            write!(f, "{}:{}", self.path, self.key)
        }
    }
}

impl fmt::Display for ManifestDiagnosticKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidToml => f.write_str("invalid TOML"),
            Self::MissingField => f.write_str("missing required field"),
            Self::UnknownField => f.write_str("unknown field"),
            Self::InvalidType => f.write_str("invalid type"),
            Self::InvalidPackageId { expected } => {
                write!(f, "invalid package id; expected `{expected}`")
            }
            Self::InvalidVersion => f.write_str("invalid semantic version"),
            Self::InvalidVersionConstraint => f.write_str("invalid version constraint"),
            Self::InvalidWorkspaceMemberPath => f.write_str("invalid workspace member path"),
            Self::DuplicateWorkspaceMember => f.write_str("duplicate workspace member"),
            Self::InvalidBuildPath => f.write_str("invalid build path"),
            Self::InvalidSolver => f.write_str("invalid solver"),
            Self::InvalidLockfileSchema => f.write_str("invalid lockfile schema"),
            Self::DuplicateLockPackage => f.write_str("duplicate locked package"),
            Self::DuplicateDependency => f.write_str("duplicate dependency"),
            Self::MissingLockPackage => f.write_str("missing locked package"),
            Self::LockVersionMismatch => f.write_str("lockfile version mismatch"),
            Self::UnknownLockedDependency => f.write_str("unknown locked dependency"),
            Self::InvalidLockSource => f.write_str("invalid lock source"),
            Self::InvalidDependencyVersion => f.write_str("invalid dependency version"),
            Self::DuplicatePackageId => f.write_str("duplicate package id"),
            Self::UnsupportedEdition => f.write_str("unsupported edition"),
            Self::DependencyCycle => f.write_str("dependency cycle"),
            Self::DuplicateFeature => f.write_str("duplicate feature"),
        }
    }
}

impl fmt::Display for ManifestValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPackageId {
                package_id,
                expected,
            } => {
                write!(
                    f,
                    "invalid package id `{package_id}`; expected lowercase snake_case matching `{expected}`"
                )
            }
        }
    }
}

impl Error for ManifestValidationError {}

#[cfg(test)]
mod tests;
