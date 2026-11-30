//! Canonical store primitives shared by artifact schemas.
//!
//! Canonical behavior is specified in the
//! [store design spec](../../../../doc/design/mizar-artifact/en/store.md).

use std::{
    collections::BTreeMap,
    error::Error,
    fmt, fs, io,
    path::{Path, PathBuf},
    str::FromStr,
    sync::atomic::{AtomicU64, Ordering},
};

use mizar_session::{Hash, domain_hasher, hash_text};

/// Hash construction label for artifact-framed hashes.
pub const ARTIFACT_HASH_CONSTRUCTION: &str = "mizar-artifact/artifact-framed-hash-text/v1";

const HASH_FRAME_VERSION: &str = "mizar-artifact/hash-frame/v1";
const TEMP_FILE_PREFIX: &str = ".mizar-artifact-tmp";
const TEMP_FILE_ATTEMPTS: usize = 32;
const BINARY_MAGIC: &[u8; 8] = b"MIZBIN\0\0";
const BINARY_HEADER_LEN: usize = 72;
const BINARY_INTEGRITY_DOMAIN: &str = "mizar-artifact/binary-integrity/v1";
const COMPACT_INTEGRITY_DOMAIN: &str = "mizar-artifact/binary-integrity/v2";
const COMPACT_BYTE_LIMIT: usize = 64 * 1024 * 1024;
const COMPACT_ENTRY_LIMIT: usize = 1_000_000;

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Schema-independent canonical JSON value used by published artifact schemas.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CanonicalJson {
    /// JSON `null`.
    Null,
    /// JSON boolean.
    Bool(bool),
    /// JSON integer number.
    Integer(i64),
    /// JSON string.
    String(String),
    /// JSON array.
    Array(Vec<CanonicalJson>),
    /// JSON object with sorted, unique member names.
    Object(BTreeMap<String, CanonicalJson>),
}

/// Errors produced while constructing canonical JSON values.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CanonicalJsonError {
    /// An object field name appeared more than once.
    DuplicateObjectKey { key: String },
}

/// A schema version in `major.minor` form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SchemaVersion {
    major: u16,
    minor: u16,
}

/// Errors produced while parsing a schema version string.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchemaVersionParseError {
    /// The version string does not have `major.minor` shape.
    Malformed { actual: String },
}

/// Policy for minor-version compatibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MinorVersionPolicy {
    /// Accept versions up to the supported minor version.
    UpToSupported,
    /// Accept newer minor versions after the schema declares forward compatibility.
    AllowNewer,
}

/// Supported schema-version range for one schema family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaVersionSupport {
    family: String,
    major: u16,
    max_minor: u16,
    minor_policy: MinorVersionPolicy,
}

/// Errors produced while checking schema-version compatibility.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchemaVersionError {
    /// The artifact did not contain a `schema_version` field.
    Missing {
        /// Diagnostic context shared by all schema-version errors.
        context: SchemaVersionErrorContext,
    },
    /// The artifact version could not be parsed.
    Malformed {
        /// Diagnostic context shared by all schema-version errors.
        context: SchemaVersionErrorContext,
        /// The malformed version string.
        actual: String,
    },
    /// The artifact major version differs from the supported major version.
    MajorMismatch {
        /// Diagnostic context shared by all schema-version errors.
        context: SchemaVersionErrorContext,
        /// Supported major version.
        expected: u16,
        /// Actual major version.
        actual: u16,
        /// Full actual schema version.
        actual_version: SchemaVersion,
    },
    /// The artifact minor version is newer than the supported range.
    MinorTooNew {
        /// Diagnostic context shared by all schema-version errors.
        context: SchemaVersionErrorContext,
        /// Highest directly supported minor version.
        supported: u16,
        /// Actual minor version.
        actual: u16,
        /// Full actual schema version.
        actual_version: SchemaVersion,
    },
}

/// Diagnostic context shared by schema-version compatibility errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaVersionErrorContext {
    family: String,
    supported_range: String,
    artifact_path: Option<String>,
}

/// Artifact hash class used for domain separation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HashClass {
    /// Dependency-facing exported interface hash.
    Interface,
    /// Full stable published projection hash.
    Implementation,
    /// Projected diagnostics and explanation-handle hash.
    Diagnostic,
    /// Published artifact equivalence hash.
    Artifact,
}

/// Object-key path used to exclude local metadata from hash inputs.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FieldPath {
    segments: Vec<String>,
}

/// Errors produced while constructing field paths.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldPathError {
    /// Field paths must contain at least one object-key segment.
    Empty,
}

/// Portable artifact-root-relative published path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, std::hash::Hash)]
pub struct PublishedArtifactPath {
    relative: String,
}

/// A completed store-level write result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedArtifactWrite {
    /// Published path relative to the artifact root.
    pub path: PublishedArtifactPath,
    /// Store-level artifact hash over canonical content after exclusions.
    pub artifact_hash: Hash,
}

/// A completed store-level read result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedArtifactRead {
    /// Published path relative to the artifact root.
    pub path: PublishedArtifactPath,
    /// Canonical JSON value reconstructed from disk.
    pub value: CanonicalJson,
    /// Store-level artifact hash when the caller supplied a hash domain.
    pub artifact_hash: Option<Hash>,
}

/// Additional validation requested during a store-level read.
#[derive(Debug, Clone, Copy, Default)]
pub struct PublishedArtifactReadOptions<'a> {
    /// Store-level artifact hash domain to compute while reading.
    pub artifact_hash_domain: Option<&'a CanonicalHashDomain>,
    /// Hash-excluded paths declared by the referenced schema.
    pub hash_excluded_paths: &'a [FieldPath],
    /// Expected artifact hash from a manifest entry.
    pub expected_artifact_hash: Option<Hash>,
}

/// Location in artifact text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtifactTextLocation {
    /// Zero-based byte offset.
    pub byte_offset: usize,
    /// One-based line number.
    pub line: usize,
    /// One-based Unicode scalar column.
    pub column: usize,
}

/// Path validation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PublishedPathError {
    /// The path is empty.
    Empty,
    /// The path is absolute.
    Absolute,
    /// The path uses a shell-home prefix.
    HomeRelative,
    /// The path contains a backslash separator.
    Backslash,
    /// The path contains an empty segment.
    EmptySegment,
    /// The path contains a `.` segment.
    CurrentSegment,
    /// The path contains a `..` segment.
    ParentSegment,
    /// The path contains a drive-prefix or colon segment.
    DrivePrefix,
    /// The path resolves outside the artifact root.
    RootEscape,
    /// The final path is a symlink.
    SymlinkEscape,
}

/// Filesystem operation that failed while reading or writing an artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreIoOperation {
    /// Create an artifact root or parent directory.
    CreateDirectory,
    /// Resolve a path to its canonical filesystem location.
    Canonicalize,
    /// Open a temporary artifact file.
    OpenTemporary,
    /// Write a temporary artifact file.
    WriteTemporary,
    /// Flush a temporary artifact file.
    FlushTemporary,
    /// Read a temporary artifact file for post-write validation.
    VerifyTemporary,
    /// Rename a temporary artifact file to the final path.
    Rename,
    /// Flush the containing directory.
    FlushDirectory,
    /// Read a published artifact file.
    Read,
}

/// Store-level I/O and corruption errors.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreIoError {
    /// Published path validation failed.
    Path {
        /// Path involved in the error.
        path: String,
        /// Validation failure reason.
        reason: PublishedPathError,
    },
    /// A filesystem operation failed.
    Io {
        /// Path involved in the error.
        path: String,
        /// Operation that failed.
        operation: StoreIoOperation,
        /// Platform error kind.
        kind: io::ErrorKind,
        /// Platform error text.
        message: String,
    },
    /// A caller supplied a non-artifact hash domain for publication integrity.
    NonArtifactHashDomain {
        /// Supplied hash class.
        class: HashClass,
    },
    /// Expected artifact hash validation requires a hash domain.
    MissingHashDomain {
        /// Path involved in the error.
        path: String,
    },
    /// Post-write verification observed different bytes than were written.
    TemporaryVerificationMismatch {
        /// Temporary path involved in the error.
        path: String,
    },
    /// Store could not allocate a temporary artifact file name.
    TemporaryNameExhausted {
        /// Final path that could not be published.
        path: String,
    },
    /// A published artifact was not valid UTF-8.
    InvalidUtf8 {
        /// Artifact path.
        path: String,
        /// Location of the invalid byte.
        location: ArtifactTextLocation,
    },
    /// A published artifact was not valid canonical JSON.
    CorruptCanonicalJson {
        /// Artifact path.
        path: String,
        /// Location of the parse failure.
        location: ArtifactTextLocation,
        /// Human-readable reason.
        reason: String,
    },
    /// A published artifact parsed as JSON but was not in canonical spelling.
    NonCanonicalJson {
        /// Artifact path.
        path: String,
        /// Location of the canonicality failure.
        location: ArtifactTextLocation,
    },
    /// A published artifact was not valid canonical binary.
    CorruptCanonicalBinary {
        /// Artifact path.
        path: String,
        /// Human-readable reason.
        reason: String,
    },
    /// The computed artifact hash did not match the expected hash.
    ArtifactHashMismatch {
        /// Artifact path.
        path: String,
        /// Expected hash.
        expected: Hash,
        /// Actual hash.
        actual: Hash,
    },
}

/// Domain metadata for artifact-framed canonical hashes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalHashDomain {
    class: HashClass,
    schema_family: String,
    schema_version: SchemaVersion,
}

impl CanonicalJson {
    /// Builds a canonical JSON object while rejecting duplicate field names.
    pub fn object<I, K>(fields: I) -> Result<Self, CanonicalJsonError>
    where
        I: IntoIterator<Item = (K, Self)>,
        K: Into<String>,
    {
        let mut object = BTreeMap::new();
        for (key, value) in fields {
            let key = key.into();
            if object.insert(key.clone(), value).is_some() {
                return Err(CanonicalJsonError::DuplicateObjectKey { key });
            }
        }
        Ok(Self::Object(object))
    }

    /// Builds a canonical JSON array.
    pub fn array(values: impl IntoIterator<Item = Self>) -> Self {
        Self::Array(values.into_iter().collect())
    }

    /// Builds a canonical JSON string.
    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    /// Builds a canonical JSON integer.
    pub const fn integer(value: i64) -> Self {
        Self::Integer(value)
    }

    /// Builds a canonical JSON boolean.
    pub const fn bool(value: bool) -> Self {
        Self::Bool(value)
    }

    /// Builds a canonical JSON null.
    pub const fn null() -> Self {
        Self::Null
    }
}

impl fmt::Display for CanonicalJsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateObjectKey { key } => {
                write!(formatter, "duplicate canonical JSON object key `{key}`")
            }
        }
    }
}

impl Error for CanonicalJsonError {}

impl SchemaVersion {
    /// Builds a schema version.
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// Returns the major version.
    pub const fn major(self) -> u16 {
        self.major
    }

    /// Returns the minor version.
    pub const fn minor(self) -> u16 {
        self.minor
    }
}

impl fmt::Display for SchemaVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.major, self.minor)
    }
}

impl FromStr for SchemaVersion {
    type Err = SchemaVersionParseError;

    fn from_str(actual: &str) -> Result<Self, Self::Err> {
        let Some((major, minor)) = actual.split_once('.') else {
            return Err(SchemaVersionParseError::Malformed {
                actual: actual.to_owned(),
            });
        };
        if minor.contains('.') || major.is_empty() || minor.is_empty() {
            return Err(SchemaVersionParseError::Malformed {
                actual: actual.to_owned(),
            });
        }
        let Ok(major) = major.parse::<u16>() else {
            return Err(SchemaVersionParseError::Malformed {
                actual: actual.to_owned(),
            });
        };
        let Ok(minor) = minor.parse::<u16>() else {
            return Err(SchemaVersionParseError::Malformed {
                actual: actual.to_owned(),
            });
        };
        Ok(Self { major, minor })
    }
}

impl fmt::Display for SchemaVersionParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed { actual } => {
                write!(formatter, "malformed schema version `{actual}`")
            }
        }
    }
}

impl Error for SchemaVersionParseError {}

impl SchemaVersionSupport {
    /// Builds a supported schema-version range.
    pub fn new(
        family: impl Into<String>,
        major: u16,
        max_minor: u16,
        minor_policy: MinorVersionPolicy,
    ) -> Self {
        Self {
            family: family.into(),
            major,
            max_minor,
            minor_policy,
        }
    }

    /// Checks an artifact schema version against this support policy.
    pub fn check(&self, actual: Option<&str>) -> Result<SchemaVersion, SchemaVersionError> {
        self.check_with_context(actual, None)
    }

    /// Checks an artifact schema version and records the artifact path in errors.
    pub fn check_at_path(
        &self,
        actual: Option<&str>,
        artifact_path: impl Into<String>,
    ) -> Result<SchemaVersion, SchemaVersionError> {
        self.check_with_context(actual, Some(artifact_path.into()))
    }

    /// Returns the human-readable supported version range.
    pub fn supported_range(&self) -> String {
        match self.minor_policy {
            MinorVersionPolicy::UpToSupported => {
                format!("{}.0..={}.{}", self.major, self.major, self.max_minor)
            }
            MinorVersionPolicy::AllowNewer => format!("{}.0..={}.x", self.major, self.major),
        }
    }

    fn check_with_context(
        &self,
        actual: Option<&str>,
        artifact_path: Option<String>,
    ) -> Result<SchemaVersion, SchemaVersionError> {
        let context = self.error_context(artifact_path);
        let Some(actual) = actual else {
            return Err(SchemaVersionError::Missing { context });
        };
        let version =
            actual
                .parse::<SchemaVersion>()
                .map_err(|_| SchemaVersionError::Malformed {
                    context: context.clone(),
                    actual: actual.to_owned(),
                })?;
        if version.major != self.major {
            return Err(SchemaVersionError::MajorMismatch {
                context,
                expected: self.major,
                actual: version.major,
                actual_version: version,
            });
        }
        if version.minor > self.max_minor && self.minor_policy == MinorVersionPolicy::UpToSupported
        {
            return Err(SchemaVersionError::MinorTooNew {
                context,
                supported: self.max_minor,
                actual: version.minor,
                actual_version: version,
            });
        }
        Ok(version)
    }

    fn error_context(&self, artifact_path: Option<String>) -> SchemaVersionErrorContext {
        SchemaVersionErrorContext {
            family: self.family.clone(),
            supported_range: self.supported_range(),
            artifact_path,
        }
    }
}

impl SchemaVersionErrorContext {
    /// Returns the schema family.
    pub fn family(&self) -> &str {
        &self.family
    }

    /// Returns the supported version range.
    pub fn supported_range(&self) -> &str {
        &self.supported_range
    }

    /// Returns the artifact path when the caller supplied one.
    pub fn artifact_path(&self) -> Option<&str> {
        self.artifact_path.as_deref()
    }
}

impl fmt::Display for SchemaVersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing { context } => {
                write!(
                    formatter,
                    "{} artifact{} is missing schema_version; supported versions: {}",
                    context.family(),
                    display_artifact_path(context),
                    context.supported_range()
                )
            }
            Self::Malformed { context, actual } => {
                write!(
                    formatter,
                    "{} artifact{} has malformed schema_version `{actual}`; supported versions: {}",
                    context.family(),
                    display_artifact_path(context),
                    context.supported_range()
                )
            }
            Self::MajorMismatch {
                context,
                expected,
                actual,
                actual_version,
            } => {
                write!(
                    formatter,
                    "{} artifact{} schema version {actual_version} has major version {actual}, \
                     which is incompatible with supported major version {expected}; supported \
                     versions: {}",
                    context.family(),
                    display_artifact_path(context),
                    context.supported_range()
                )
            }
            Self::MinorTooNew {
                context,
                supported,
                actual,
                actual_version,
            } => {
                write!(
                    formatter,
                    "{} artifact{} schema version {actual_version} has minor version {actual}, \
                     which is newer than supported minor version {supported}; supported versions: {}",
                    context.family(),
                    display_artifact_path(context),
                    context.supported_range()
                )
            }
        }
    }
}

impl Error for SchemaVersionError {}

impl HashClass {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Interface => "interface",
            Self::Implementation => "implementation",
            Self::Diagnostic => "diagnostic",
            Self::Artifact => "artifact",
        }
    }
}

impl FieldPath {
    /// Builds an object-key field path.
    ///
    /// Paths address object keys only. Missing paths have no effect, parent
    /// exclusions remove the whole subtree, and paths do not traverse arrays.
    pub fn new<I, S>(segments: I) -> Result<Self, FieldPathError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let segments = segments.into_iter().map(Into::into).collect::<Vec<_>>();
        if segments.is_empty() {
            return Err(FieldPathError::Empty);
        }
        Ok(Self { segments })
    }

    fn segments(&self) -> &[String] {
        &self.segments
    }
}

impl fmt::Display for FieldPathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(formatter, "hash-exclusion field path must not be empty"),
        }
    }
}

impl Error for FieldPathError {}

impl fmt::Display for HashClass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl fmt::Display for PublishedPathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("path must not be empty"),
            Self::Absolute => formatter.write_str("path must be artifact-root-relative"),
            Self::HomeRelative => formatter.write_str("path must not use a home-relative prefix"),
            Self::Backslash => formatter.write_str("path must use `/` separators"),
            Self::EmptySegment => formatter.write_str("path must not contain empty segments"),
            Self::CurrentSegment => formatter.write_str("path must not contain `.` segments"),
            Self::ParentSegment => formatter.write_str("path must not contain `..` segments"),
            Self::DrivePrefix => {
                formatter.write_str("path must not contain drive-prefix or colon segments")
            }
            Self::RootEscape => formatter.write_str("path resolves outside the artifact root"),
            Self::SymlinkEscape => formatter.write_str("final path must not be a symlink"),
        }
    }
}

impl fmt::Display for StoreIoOperation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateDirectory => formatter.write_str("create directory"),
            Self::Canonicalize => formatter.write_str("canonicalize path"),
            Self::OpenTemporary => formatter.write_str("open temporary artifact"),
            Self::WriteTemporary => formatter.write_str("write temporary artifact"),
            Self::FlushTemporary => formatter.write_str("flush temporary artifact"),
            Self::VerifyTemporary => formatter.write_str("verify temporary artifact"),
            Self::Rename => formatter.write_str("rename temporary artifact"),
            Self::FlushDirectory => formatter.write_str("flush containing directory"),
            Self::Read => formatter.write_str("read artifact"),
        }
    }
}

impl fmt::Display for StoreIoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path { path, reason } => write!(
                formatter,
                "`{path}` is not a valid published artifact path: {reason}"
            ),
            Self::Io {
                path,
                operation,
                kind,
                message,
            } => write!(
                formatter,
                "failed to {operation} at `{path}` ({kind:?}): {message}"
            ),
            Self::NonArtifactHashDomain { class } => write!(
                formatter,
                "store-level artifact publication requires hash class `artifact`, got `{class}`"
            ),
            Self::MissingHashDomain { path } => write!(
                formatter,
                "expected artifact hash for `{path}` cannot be checked without an artifact hash domain"
            ),
            Self::TemporaryVerificationMismatch { path } => write!(
                formatter,
                "temporary artifact `{path}` did not re-read as the bytes just written"
            ),
            Self::TemporaryNameExhausted { path } => write!(
                formatter,
                "could not allocate a temporary artifact path while publishing `{path}`"
            ),
            Self::InvalidUtf8 { path, location } => write!(
                formatter,
                "`{path}` is not UTF-8 at byte {}, line {}, column {}",
                location.byte_offset, location.line, location.column
            ),
            Self::CorruptCanonicalJson {
                path,
                location,
                reason,
            } => write!(
                formatter,
                "`{path}` is not canonical JSON at byte {}, line {}, column {}: {reason}",
                location.byte_offset, location.line, location.column
            ),
            Self::NonCanonicalJson { path, location } => write!(
                formatter,
                "`{path}` is not in canonical JSON spelling at byte {}, line {}, column {}",
                location.byte_offset, location.line, location.column
            ),
            Self::CorruptCanonicalBinary { path, reason } => {
                write!(formatter, "`{path}` is not canonical binary: {reason}")
            }
            Self::ArtifactHashMismatch {
                path,
                expected,
                actual,
            } => write!(
                formatter,
                "`{path}` artifact hash mismatch: expected {expected:?}, actual {actual:?}"
            ),
        }
    }
}

impl Error for StoreIoError {}

impl PublishedArtifactPath {
    /// Builds and validates a portable published artifact path.
    pub fn new(path: impl Into<String>) -> Result<Self, StoreIoError> {
        let relative = path.into();
        validate_published_path(&relative)?;
        Ok(Self { relative })
    }

    /// Returns the artifact-root-relative path string.
    pub fn as_str(&self) -> &str {
        &self.relative
    }

    fn join_under(&self, root: &Path) -> PathBuf {
        let mut path = root.to_path_buf();
        for segment in self.relative.split('/') {
            path.push(segment);
        }
        path
    }

    fn parent_segments(&self) -> Vec<&str> {
        let mut segments = self.relative.split('/').collect::<Vec<_>>();
        segments.pop();
        segments
    }
}

impl fmt::Display for PublishedArtifactPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.relative)
    }
}

impl FromStr for PublishedArtifactPath {
    type Err = StoreIoError;

    fn from_str(path: &str) -> Result<Self, Self::Err> {
        Self::new(path)
    }
}

impl CanonicalHashDomain {
    /// Builds a canonical hash domain.
    pub fn new(
        class: HashClass,
        schema_family: impl Into<String>,
        schema_version: SchemaVersion,
    ) -> Self {
        Self {
            class,
            schema_family: schema_family.into(),
            schema_version,
        }
    }

    /// Returns the hash class.
    pub const fn class(&self) -> HashClass {
        self.class
    }

    /// Returns the artifact-framed hash input text before it is hashed.
    pub fn hash_input(&self, value: &CanonicalJson, excluded_paths: &[FieldPath]) -> String {
        let mut input = String::new();
        push_frame_part(&mut input, "frame", HASH_FRAME_VERSION);
        push_frame_part(&mut input, "construction", ARTIFACT_HASH_CONSTRUCTION);
        push_frame_part(&mut input, "class", self.class.as_str());
        push_frame_part(&mut input, "schema-family", &self.schema_family);
        push_frame_part(
            &mut input,
            "schema-version",
            &self.schema_version.to_string(),
        );
        let paths = excluded_paths
            .iter()
            .map(FieldPath::segments)
            .collect::<Vec<_>>();
        input.push_str("canonical-json:");
        let start = input.len();
        write_canonical_json(value, &mut input, &paths);
        input.push('\n');
        let length = input.len() - start;
        input.insert_str(start, &format!("{length}:"));
        input.push('\n');
        input
    }

    /// Computes the artifact-framed hash for a canonical JSON value.
    pub fn hash(&self, value: &CanonicalJson, excluded_paths: &[FieldPath]) -> Hash {
        hash_text(&self.hash_input(value, excluded_paths))
    }
}

/// Builds the store-level artifact hash domain for a published schema.
pub fn artifact_hash_domain(
    schema_family: impl Into<String>,
    schema_version: SchemaVersion,
) -> CanonicalHashDomain {
    CanonicalHashDomain::new(HashClass::Artifact, schema_family, schema_version)
}

/// Atomically writes a canonical binary published artifact under an artifact root.
pub fn write_published_artifact(
    artifact_root: impl AsRef<Path>,
    path: &PublishedArtifactPath,
    value: &CanonicalJson,
    domain: &CanonicalHashDomain,
    excluded_paths: &[FieldPath],
) -> Result<PublishedArtifactWrite, StoreIoError> {
    ensure_artifact_hash_domain(domain)?;
    let bytes = encode_canonical_binary(
        value,
        path.as_str().split('/').next() == Some("proof-witnesses"),
    )
    .map_err(|mut error| {
        if let StoreIoError::CorruptCanonicalBinary { path: failed, .. } = &mut error {
            *failed = path.as_str().to_owned();
        }
        error
    })?;
    let root = canonical_artifact_root_for_write(artifact_root.as_ref())?;
    let final_path = path.join_under(&root);
    let parent = ensure_parent_directories(&root, path)?;

    let artifact_hash = domain.hash(value, excluded_paths);
    commit_with_temporary_candidates(
        &final_path,
        &parent,
        &bytes,
        (0..TEMP_FILE_ATTEMPTS).map(|_| temporary_path_for(&final_path)),
    )?;

    Ok(PublishedArtifactWrite {
        path: path.clone(),
        artifact_hash,
    })
}

/// Parses untrusted canonical JSON bytes without accessing the filesystem.
/// The artifact path supplies diagnostic context only.
pub fn parse_canonical_json_bytes(
    bytes: &[u8],
    artifact_path: &str,
) -> Result<CanonicalJson, StoreIoError> {
    let text = std::str::from_utf8(bytes).map_err(|error| StoreIoError::InvalidUtf8 {
        path: artifact_path.to_owned(),
        location: location_for_byte_prefix(&bytes[..error.valid_up_to()]),
    })?;
    parse_canonical_json_artifact(text, artifact_path)
}

/// Parses canonical binary or legacy canonical JSON without filesystem access.
/// The artifact path supplies diagnostic context only.
pub fn parse_artifact_bytes(
    bytes: &[u8],
    artifact_path: &str,
) -> Result<CanonicalJson, StoreIoError> {
    if !bytes.starts_with(BINARY_MAGIC) {
        return parse_canonical_json_bytes(bytes, artifact_path);
    }
    parse_canonical_binary(bytes).map_err(|reason| StoreIoError::CorruptCanonicalBinary {
        path: artifact_path.to_owned(),
        reason: reason.to_owned(),
    })
}

/// Reads and validates a binary or legacy JSON artifact under an artifact root.
pub fn read_published_artifact(
    artifact_root: impl AsRef<Path>,
    path: &PublishedArtifactPath,
    options: PublishedArtifactReadOptions<'_>,
) -> Result<PublishedArtifactRead, StoreIoError> {
    if let Some(domain) = options.artifact_hash_domain {
        ensure_artifact_hash_domain(domain)?;
    } else if options.expected_artifact_hash.is_some() {
        return Err(StoreIoError::MissingHashDomain {
            path: path.as_str().to_owned(),
        });
    }

    let root = canonical_artifact_root_for_read(artifact_root.as_ref())?;
    let final_path = path.join_under(&root);
    let metadata = fs::symlink_metadata(&final_path)
        .map_err(|error| io_error(path.as_str(), StoreIoOperation::Read, error))?;
    if metadata.file_type().is_symlink() {
        return Err(StoreIoError::Path {
            path: path.as_str().to_owned(),
            reason: PublishedPathError::SymlinkEscape,
        });
    }
    let canonical_final = fs::canonicalize(&final_path)
        .map_err(|error| io_error(path.as_str(), StoreIoOperation::Canonicalize, error))?;
    ensure_under_root(path.as_str(), &root, &canonical_final)?;

    let bytes = fs::read(&final_path)
        .map_err(|error| io_error(path.as_str(), StoreIoOperation::Read, error))?;
    let value = parse_artifact_bytes(&bytes, path.as_str())?;
    let artifact_hash = options
        .artifact_hash_domain
        .map(|domain| domain.hash(&value, options.hash_excluded_paths));

    if let (Some(expected), Some(actual)) = (options.expected_artifact_hash, artifact_hash)
        && expected != actual
    {
        return Err(StoreIoError::ArtifactHashMismatch {
            path: path.as_str().to_owned(),
            expected,
            actual,
        });
    }

    Ok(PublishedArtifactRead {
        path: path.clone(),
        value,
        artifact_hash,
    })
}

/// Serializes a canonical value in a plain compact binary envelope, falling back
/// to version one for values exceeding compact format limits.
/// Rejects nesting deeper than the binary reader's limit of 128.
pub fn canonical_binary_bytes(value: &CanonicalJson) -> Result<Vec<u8>, StoreIoError> {
    encode_canonical_binary(value, false)
}

fn encode_canonical_binary(value: &CanonicalJson, compress: bool) -> Result<Vec<u8>, StoreIoError> {
    let encoded = (|| {
        if let Some(mut payload) = compact_payload(value)? {
            let mut flags = 1;
            if compress {
                let compressed = miniz_oxide::deflate::compress_to_vec(&payload, 6);
                if compressed.len() + 8 < payload.len() {
                    let mut stored = (payload.len() as u64).to_le_bytes().to_vec();
                    stored.extend_from_slice(&compressed);
                    payload = stored;
                    flags = 3;
                }
            }
            Ok(binary_envelope(&payload, 2, flags))
        } else {
            let mut payload = Vec::new();
            write_binary_value(value, &mut payload, 0)?;
            Ok(binary_envelope(&payload, 1, 1))
        }
    })();
    encoded.map_err(|reason: &str| StoreIoError::CorruptCanonicalBinary {
        path: "<memory>".to_owned(),
        reason: reason.to_owned(),
    })
}

fn binary_envelope(payload: &[u8], version: u32, flags: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(BINARY_HEADER_LEN + payload.len());
    bytes.extend_from_slice(BINARY_MAGIC);
    for field in [version, 1, 1, flags] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    bytes.extend_from_slice(&(BINARY_HEADER_LEN as u64).to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    let domain = if version == 1 {
        BINARY_INTEGRITY_DOMAIN
    } else {
        COMPACT_INTEGRITY_DOMAIN
    };
    let mut hasher = domain_hasher(domain);
    hasher.update(&bytes);
    hasher.update(payload);
    bytes.extend_from_slice(hasher.finalize().as_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum CompactNode {
    Null,
    Bool(bool),
    Integer(i64),
    String(usize),
    Array(Vec<usize>),
    Object(Vec<(usize, usize)>),
}

fn compact_payload(value: &CanonicalJson) -> Result<Option<Vec<u8>>, &'static str> {
    let Some(expanded) = compact_source_size(value, 0, &mut 0)? else {
        return Ok(None);
    };
    let mut texts = BTreeMap::new();
    let mut nodes = BTreeMap::new();
    if compact_intern(value, &mut texts, &mut nodes).is_none() {
        return Ok(None);
    }
    let mut payload = (expanded as u64).to_le_bytes().to_vec();
    write_varint(texts.len() as u64, &mut payload);
    let mut texts: Vec<_> = texts.into_iter().collect();
    texts.sort_unstable_by_key(|(_, id)| *id);
    for (text, _) in texts {
        if let Some(hash) = Hash::from_lower_hex(text) {
            payload.push(1);
            payload.extend_from_slice(hash.as_bytes());
        } else {
            payload.push(0);
            write_varint(text.len() as u64, &mut payload);
            payload.extend_from_slice(text.as_bytes());
        }
    }
    write_varint(nodes.len() as u64, &mut payload);
    let mut nodes: Vec<_> = nodes.into_iter().collect();
    nodes.sort_unstable_by_key(|(_, id)| *id);
    for (node, _) in nodes {
        match node {
            CompactNode::Null => payload.push(0),
            CompactNode::Bool(value) => payload.push(if value { 2 } else { 1 }),
            CompactNode::Integer(value) => {
                payload.push(3);
                write_varint(((value as u64) << 1) ^ ((value >> 63) as u64), &mut payload);
            }
            CompactNode::String(id) => {
                payload.push(4);
                write_varint(id as u64, &mut payload);
            }
            CompactNode::Array(children) => {
                payload.push(5);
                write_varint(children.len() as u64, &mut payload);
                for id in children {
                    write_varint(id as u64, &mut payload);
                }
            }
            CompactNode::Object(fields) => {
                payload.push(6);
                write_varint(fields.len() as u64, &mut payload);
                for (key, value) in fields {
                    write_varint(key as u64, &mut payload);
                    write_varint(value as u64, &mut payload);
                }
            }
        }
    }
    Ok((payload.len() <= COMPACT_BYTE_LIMIT).then_some(payload))
}

fn compact_source_size(
    value: &CanonicalJson,
    depth: usize,
    occurrences: &mut usize,
) -> Result<Option<usize>, &'static str> {
    if depth > 128 {
        return Err("binary nesting exceeds 128");
    }
    *occurrences += 1;
    if *occurrences > COMPACT_ENTRY_LIMIT {
        return Ok(None);
    }
    let mut size = match value {
        CanonicalJson::Null | CanonicalJson::Bool(_) => 1,
        CanonicalJson::Integer(_) | CanonicalJson::Array(_) | CanonicalJson::Object(_) => 9,
        CanonicalJson::String(text) => {
            return Ok(text
                .len()
                .checked_add(9)
                .filter(|size| *size <= COMPACT_BYTE_LIMIT));
        }
    };
    match value {
        CanonicalJson::Array(children) => {
            for child in children {
                let Some(child_size) = compact_source_size(child, depth + 1, occurrences)? else {
                    return Ok(None);
                };
                size += child_size;
                if size > COMPACT_BYTE_LIMIT {
                    return Ok(None);
                }
            }
        }
        CanonicalJson::Object(fields) => {
            for (key, child) in fields {
                let Some(child_size) = compact_source_size(child, depth + 1, occurrences)? else {
                    return Ok(None);
                };
                let Some(next_size) = size
                    .checked_add(8)
                    .and_then(|size| size.checked_add(key.len()))
                    .and_then(|size| size.checked_add(child_size))
                else {
                    return Ok(None);
                };
                size = next_size;
                if size > COMPACT_BYTE_LIMIT {
                    return Ok(None);
                }
            }
        }
        _ => {}
    }
    Ok(Some(size))
}

fn compact_text<'a>(text: &'a str, texts: &mut BTreeMap<&'a str, usize>) -> Option<usize> {
    let next = texts.len();
    if let Some(id) = texts.get(text) {
        Some(*id)
    } else if next < COMPACT_ENTRY_LIMIT {
        texts.insert(text, next);
        Some(next)
    } else {
        None
    }
}

fn compact_intern<'a>(
    value: &'a CanonicalJson,
    texts: &mut BTreeMap<&'a str, usize>,
    nodes: &mut BTreeMap<CompactNode, usize>,
) -> Option<usize> {
    let node = match value {
        CanonicalJson::Null => CompactNode::Null,
        CanonicalJson::Bool(value) => CompactNode::Bool(*value),
        CanonicalJson::Integer(value) => CompactNode::Integer(*value),
        CanonicalJson::String(text) => CompactNode::String(compact_text(text, texts)?),
        CanonicalJson::Array(children) => CompactNode::Array(
            children
                .iter()
                .map(|child| compact_intern(child, texts, nodes))
                .collect::<Option<_>>()?,
        ),
        CanonicalJson::Object(fields) => CompactNode::Object(
            fields
                .iter()
                .map(|(key, child)| {
                    Some((
                        compact_text(key, texts)?,
                        compact_intern(child, texts, nodes)?,
                    ))
                })
                .collect::<Option<_>>()?,
        ),
    };
    let next = nodes.len();
    if let Some(id) = nodes.get(&node) {
        Some(*id)
    } else if next < COMPACT_ENTRY_LIMIT {
        nodes.insert(node, next);
        Some(next)
    } else {
        None
    }
}

fn write_varint(mut value: u64, output: &mut Vec<u8>) {
    while value >= 128 {
        output.push(value as u8 | 128);
        value >>= 7;
    }
    output.push(value as u8);
}

fn write_binary_value(
    value: &CanonicalJson,
    bytes: &mut Vec<u8>,
    depth: usize,
) -> Result<(), &'static str> {
    if depth > 128 {
        return Err("binary nesting exceeds 128");
    }
    match value {
        CanonicalJson::Null => bytes.push(0),
        CanonicalJson::Bool(value) => bytes.push(if *value { 2 } else { 1 }),
        CanonicalJson::Integer(value) => {
            bytes.push(3);
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        CanonicalJson::String(value) => {
            bytes.push(4);
            write_binary_string(value, bytes);
        }
        CanonicalJson::Array(values) => {
            bytes.push(5);
            bytes.extend_from_slice(&(values.len() as u64).to_le_bytes());
            for value in values {
                write_binary_value(value, bytes, depth + 1)?;
            }
        }
        CanonicalJson::Object(values) => {
            bytes.push(6);
            bytes.extend_from_slice(&(values.len() as u64).to_le_bytes());
            for (key, value) in values {
                write_binary_string(key, bytes);
                write_binary_value(value, bytes, depth + 1)?;
            }
        }
    }
    Ok(())
}

fn write_binary_string(value: &str, bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&(value.len() as u64).to_le_bytes());
    bytes.extend_from_slice(value.as_bytes());
}

fn parse_canonical_binary(bytes: &[u8]) -> Result<CanonicalJson, &'static str> {
    let mut header = bytes;
    binary_take(&mut header, 8)?;
    let version = binary_take(&mut header, 4)?;
    let compact = match version {
        [1, 0, 0, 0] => false,
        [2, 0, 0, 0] => true,
        _ => return Err("unsupported binary version"),
    };
    for reason in ["unsupported section count", "unsupported section kind"] {
        if binary_take(&mut header, 4)? != 1_u32.to_le_bytes() {
            return Err(reason);
        }
    }
    let compressed = match binary_take(&mut header, 4)? {
        [1, 0, 0, 0] => false,
        [3, 0, 0, 0] if compact => true,
        _ => return Err("unsupported section flags"),
    };
    if binary_u64(&mut header)? != BINARY_HEADER_LEN as u64 {
        return Err("invalid payload offset");
    }
    let payload_len = usize::try_from(binary_u64(&mut header)?)
        .map_err(|_| "payload length exceeds addressable input")?;
    let digest = binary_take(&mut header, 32)?;
    if BINARY_HEADER_LEN.checked_add(payload_len) != Some(bytes.len()) {
        return Err("payload length does not match envelope");
    }
    let mut hasher = domain_hasher(if compact {
        COMPACT_INTEGRITY_DOMAIN
    } else {
        BINARY_INTEGRITY_DOMAIN
    });
    hasher.update(&bytes[..40]);
    hasher.update(header);
    if digest != hasher.finalize().as_bytes() {
        return Err("binary integrity mismatch");
    }
    if compact {
        if compressed {
            let plain_len = usize::try_from(binary_u64(&mut header)?)
                .map_err(|_| "compact plain size exceeds limit")?;
            if plain_len > COMPACT_BYTE_LIMIT {
                return Err("compact plain size exceeds limit");
            }
            let mut plain = vec![0; plain_len];
            let (status, consumed, written) = miniz_oxide::inflate::core::decompress(
                &mut miniz_oxide::inflate::core::DecompressorOxide::new(),
                header,
                &mut plain,
                0,
                miniz_oxide::inflate::core::inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
            );
            if status != miniz_oxide::inflate::TINFLStatus::Done
                || consumed != header.len()
                || written != plain_len
            {
                return Err("invalid compressed compact payload");
            }
            return read_compact_payload(&plain);
        }
        return read_compact_payload(header);
    }
    let value = read_binary_value(&mut header, 0)?;
    if !header.is_empty() {
        return Err("trailing value bytes");
    }
    Ok(value)
}

fn read_varint(input: &mut &[u8]) -> Result<u64, &'static str> {
    let mut value = 0;
    for index in 0..10 {
        let byte = binary_take(input, 1)?[0];
        if index == 9 && byte > 1 {
            return Err("compact varint overflow");
        }
        value |= u64::from(byte & 127) << (index * 7);
        if byte < 128 {
            if index > 0 && byte == 0 {
                return Err("nonminimal compact varint");
            }
            return Ok(value);
        }
    }
    Err("compact varint overflow")
}

fn compact_count(input: &mut &[u8], minimum_width: usize) -> Result<usize, &'static str> {
    let count = usize::try_from(read_varint(input)?).map_err(|_| "compact count exceeds limit")?;
    if count > COMPACT_ENTRY_LIMIT || count > input.len() / minimum_width {
        return Err("compact count exceeds limit or input");
    }
    Ok(count)
}

fn compact_id(input: &mut &[u8], count: usize) -> Result<usize, &'static str> {
    let id = usize::try_from(read_varint(input)?).map_err(|_| "invalid compact reference")?;
    if id >= count {
        return Err("invalid compact reference");
    }
    Ok(id)
}

fn read_compact_payload(mut input: &[u8]) -> Result<CanonicalJson, &'static str> {
    if input.len() > COMPACT_BYTE_LIMIT {
        return Err("compact plain size exceeds limit");
    }
    let expanded = binary_u64(&mut input)?;
    if expanded > COMPACT_BYTE_LIMIT as u64 {
        return Err("compact expanded size exceeds limit");
    }
    let text_count = compact_count(&mut input, 2)?;
    let mut texts = Vec::with_capacity(text_count);
    for _ in 0..text_count {
        let text = match binary_take(&mut input, 1)?[0] {
            0 => {
                let len = usize::try_from(read_varint(&mut input)?)
                    .map_err(|_| "compact text length exceeds input")?;
                std::str::from_utf8(binary_take(&mut input, len)?)
                    .map_err(|_| "binary string is not UTF-8")?
                    .to_owned()
            }
            1 => mizar_session::lower_hex(binary_take(&mut input, 32)?),
            _ => return Err("unknown compact text tag"),
        };
        texts.push(text);
    }
    let node_count = compact_count(&mut input, 1)?;
    let mut nodes = Vec::with_capacity(node_count);
    let mut sizes: Vec<(usize, usize, usize)> = Vec::with_capacity(node_count);
    for index in 0..node_count {
        let node = match binary_take(&mut input, 1)?[0] {
            0 => CompactNode::Null,
            1 => CompactNode::Bool(false),
            2 => CompactNode::Bool(true),
            3 => {
                let value = read_varint(&mut input)?;
                CompactNode::Integer(((value >> 1) as i64) ^ -((value & 1) as i64))
            }
            4 => CompactNode::String(compact_id(&mut input, texts.len())?),
            5 => {
                let count = compact_count(&mut input, 1)?;
                let mut children = Vec::with_capacity(count);
                for _ in 0..count {
                    children.push(compact_id(&mut input, index)?);
                }
                CompactNode::Array(children)
            }
            6 => {
                let count = compact_count(&mut input, 2)?;
                let mut fields: Vec<(usize, usize)> = Vec::with_capacity(count);
                for _ in 0..count {
                    let key = compact_id(&mut input, texts.len())?;
                    let child = compact_id(&mut input, index)?;
                    if fields
                        .last()
                        .is_some_and(|(previous, _)| texts[*previous] >= texts[key])
                    {
                        return Err("binary object keys are not strictly sorted");
                    }
                    fields.push((key, child));
                }
                CompactNode::Object(fields)
            }
            _ => return Err("unknown binary value tag"),
        };
        let mut size = match &node {
            CompactNode::Null | CompactNode::Bool(_) => 1,
            CompactNode::String(id) => 9 + texts[*id].len(),
            _ => 9,
        };
        let mut occurrences: usize = 1;
        let mut height = 0;
        let mut add_child = |child: usize, key_size: usize| -> Result<(), &'static str> {
            let (child_size, child_count, child_height) = sizes[child];
            size = size
                .checked_add(key_size)
                .and_then(|size| size.checked_add(child_size))
                .ok_or("compact expansion exceeds limit")?;
            occurrences = occurrences
                .checked_add(child_count)
                .ok_or("compact expansion exceeds limit")?;
            height = height.max(child_height + 1);
            Ok(())
        };
        match &node {
            CompactNode::Array(children) => {
                for child in children {
                    add_child(*child, 0)?;
                }
            }
            CompactNode::Object(fields) => {
                for (key, child) in fields {
                    add_child(*child, 8 + texts[*key].len())?;
                }
            }
            _ => {}
        }
        if size > COMPACT_BYTE_LIMIT || occurrences > COMPACT_ENTRY_LIMIT || height > 128 {
            return Err("compact expansion exceeds limit");
        }
        sizes.push((size, occurrences, height));
        nodes.push(node);
    }
    if !input.is_empty() {
        return Err("trailing value bytes");
    }
    let root = nodes.len().checked_sub(1).ok_or("missing compact root")?;
    if sizes[root].0 as u64 != expanded {
        return Err("compact expanded size mismatch");
    }
    Ok(materialize_compact(root, &nodes, &texts))
}

fn materialize_compact(id: usize, nodes: &[CompactNode], texts: &[String]) -> CanonicalJson {
    match &nodes[id] {
        CompactNode::Null => CanonicalJson::Null,
        CompactNode::Bool(value) => CanonicalJson::Bool(*value),
        CompactNode::Integer(value) => CanonicalJson::Integer(*value),
        CompactNode::String(id) => CanonicalJson::String(texts[*id].clone()),
        CompactNode::Array(children) => CanonicalJson::Array(
            children
                .iter()
                .map(|child| materialize_compact(*child, nodes, texts))
                .collect(),
        ),
        CompactNode::Object(fields) => CanonicalJson::Object(
            fields
                .iter()
                .map(|(key, child)| {
                    (
                        texts[*key].clone(),
                        materialize_compact(*child, nodes, texts),
                    )
                })
                .collect(),
        ),
    }
}

fn binary_take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], &'static str> {
    let (value, rest) = input
        .split_at_checked(len)
        .ok_or("truncated binary value")?;
    *input = rest;
    Ok(value)
}

fn binary_u64(input: &mut &[u8]) -> Result<u64, &'static str> {
    let mut bytes = [0; 8];
    bytes.copy_from_slice(binary_take(input, 8)?);
    Ok(u64::from_le_bytes(bytes))
}

fn binary_length(input: &mut &[u8], minimum_width: usize) -> Result<usize, &'static str> {
    let len = usize::try_from(binary_u64(input)?)
        .map_err(|_| "value length exceeds addressable input")?;
    if len > input.len() / minimum_width {
        return Err("value length exceeds remaining input");
    }
    Ok(len)
}

fn read_binary_string(input: &mut &[u8]) -> Result<String, &'static str> {
    let len = binary_length(input, 1)?;
    let value =
        std::str::from_utf8(binary_take(input, len)?).map_err(|_| "binary string is not UTF-8")?;
    Ok(value.to_owned())
}

fn read_binary_value(input: &mut &[u8], depth: usize) -> Result<CanonicalJson, &'static str> {
    if depth > 128 {
        return Err("binary nesting exceeds 128");
    }
    match binary_take(input, 1)?[0] {
        0 => Ok(CanonicalJson::Null),
        1 => Ok(CanonicalJson::Bool(false)),
        2 => Ok(CanonicalJson::Bool(true)),
        3 => Ok(CanonicalJson::Integer(binary_u64(input)? as i64)),
        4 => Ok(CanonicalJson::String(read_binary_string(input)?)),
        5 => {
            let count = binary_length(input, 1)?;
            let mut values = Vec::new();
            for _ in 0..count {
                values.push(read_binary_value(input, depth + 1)?);
            }
            Ok(CanonicalJson::Array(values))
        }
        6 => {
            let count = binary_length(input, 9)?;
            let mut values = BTreeMap::new();
            for _ in 0..count {
                let key = read_binary_string(input)?;
                if values
                    .last_key_value()
                    .is_some_and(|(last, _)| last >= &key)
                {
                    return Err("binary object keys are not strictly sorted");
                }
                values.insert(key, read_binary_value(input, depth + 1)?);
            }
            Ok(CanonicalJson::Object(values))
        }
        _ => Err("unknown binary value tag"),
    }
}

/// Serializes a canonical JSON value as UTF-8 bytes ending in one newline.
pub fn canonical_json_bytes(value: &CanonicalJson) -> Vec<u8> {
    canonical_json_string(value).into_bytes()
}

/// Serializes a canonical JSON value as a UTF-8 string ending in one newline.
pub fn canonical_json_string(value: &CanonicalJson) -> String {
    let mut output = String::new();
    write_canonical_json(value, &mut output, &[]);
    output.push('\n');
    output
}

fn validate_published_path(path: &str) -> Result<(), StoreIoError> {
    if path.is_empty() {
        return Err(path_error(path, PublishedPathError::Empty));
    }
    if path.starts_with('/') || Path::new(path).is_absolute() {
        return Err(path_error(path, PublishedPathError::Absolute));
    }
    if path.starts_with('~') {
        return Err(path_error(path, PublishedPathError::HomeRelative));
    }
    if path.contains('\\') {
        return Err(path_error(path, PublishedPathError::Backslash));
    }
    for segment in path.split('/') {
        if segment.is_empty() {
            return Err(path_error(path, PublishedPathError::EmptySegment));
        }
        if segment == "." {
            return Err(path_error(path, PublishedPathError::CurrentSegment));
        }
        if segment == ".." {
            return Err(path_error(path, PublishedPathError::ParentSegment));
        }
        if segment.contains(':') {
            return Err(path_error(path, PublishedPathError::DrivePrefix));
        }
    }
    Ok(())
}

fn path_error(path: &str, reason: PublishedPathError) -> StoreIoError {
    StoreIoError::Path {
        path: path.to_owned(),
        reason,
    }
}

fn ensure_artifact_hash_domain(domain: &CanonicalHashDomain) -> Result<(), StoreIoError> {
    if domain.class() != HashClass::Artifact {
        return Err(StoreIoError::NonArtifactHashDomain {
            class: domain.class(),
        });
    }
    Ok(())
}

fn canonical_artifact_root_for_write(root: &Path) -> Result<PathBuf, StoreIoError> {
    fs::create_dir_all(root).map_err(|error| {
        io_error(
            root.display().to_string(),
            StoreIoOperation::CreateDirectory,
            error,
        )
    })?;
    fs::canonicalize(root).map_err(|error| {
        io_error(
            root.display().to_string(),
            StoreIoOperation::Canonicalize,
            error,
        )
    })
}

fn canonical_artifact_root_for_read(root: &Path) -> Result<PathBuf, StoreIoError> {
    fs::canonicalize(root).map_err(|error| {
        io_error(
            root.display().to_string(),
            StoreIoOperation::Canonicalize,
            error,
        )
    })
}

fn ensure_parent_directories(
    root: &Path,
    path: &PublishedArtifactPath,
) -> Result<PathBuf, StoreIoError> {
    let mut current = root.to_path_buf();
    for segment in path.parent_segments() {
        current.push(segment);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_dir() || metadata.file_type().is_symlink() => {
                let canonical = fs::canonicalize(&current).map_err(|error| {
                    io_error(
                        current.display().to_string(),
                        StoreIoOperation::Canonicalize,
                        error,
                    )
                })?;
                ensure_under_root(path.as_str(), root, &canonical)?;
            }
            Ok(_) => {
                return Err(io_error(
                    current.display().to_string(),
                    StoreIoOperation::CreateDirectory,
                    io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        "path exists but is not a directory",
                    ),
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&current).map_err(|error| {
                    io_error(
                        current.display().to_string(),
                        StoreIoOperation::CreateDirectory,
                        error,
                    )
                })?;
                let canonical = fs::canonicalize(&current).map_err(|error| {
                    io_error(
                        current.display().to_string(),
                        StoreIoOperation::Canonicalize,
                        error,
                    )
                })?;
                ensure_under_root(path.as_str(), root, &canonical)?;
            }
            Err(error) => {
                return Err(io_error(
                    current.display().to_string(),
                    StoreIoOperation::Canonicalize,
                    error,
                ));
            }
        }
    }
    Ok(final_parent(root, path))
}

fn final_parent(root: &Path, path: &PublishedArtifactPath) -> PathBuf {
    let mut parent = root.to_path_buf();
    for segment in path.parent_segments() {
        parent.push(segment);
    }
    parent
}

fn ensure_under_root(path: &str, root: &Path, resolved: &Path) -> Result<(), StoreIoError> {
    if resolved.starts_with(root) {
        Ok(())
    } else {
        Err(path_error(path, PublishedPathError::RootEscape))
    }
}

fn temporary_path_for(final_path: &Path) -> PathBuf {
    let parent = final_path.parent().unwrap_or_else(|| Path::new("."));
    let file_name = final_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("artifact");
    let counter = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    parent.join(format!(
        "{TEMP_FILE_PREFIX}-{}-{counter}-{file_name}",
        std::process::id()
    ))
}

fn commit_with_temporary_candidates(
    final_path: &Path,
    parent: &Path,
    bytes: &[u8],
    candidates: impl IntoIterator<Item = PathBuf>,
) -> Result<(), StoreIoError> {
    for temp_path in candidates.into_iter().take(TEMP_FILE_ATTEMPTS) {
        let result = write_temporary_artifact(&temp_path, bytes)
            .and_then(|()| rename_temporary_artifact(&temp_path, final_path))
            .and_then(|()| flush_directory(parent));

        match result {
            Ok(()) => return Ok(()),
            Err(error) if is_temporary_name_collision(&error) => {}
            Err(error) => {
                let _ = fs::remove_file(&temp_path);
                return Err(error);
            }
        }
    }

    Err(StoreIoError::TemporaryNameExhausted {
        path: final_path.display().to_string(),
    })
}

fn is_temporary_name_collision(error: &StoreIoError) -> bool {
    matches!(
        error,
        StoreIoError::Io {
            operation: StoreIoOperation::OpenTemporary,
            kind: io::ErrorKind::AlreadyExists,
            ..
        }
    )
}

fn write_temporary_artifact(temp_path: &Path, bytes: &[u8]) -> Result<(), StoreIoError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temp_path)
        .map_err(|error| {
            io_error(
                temp_path.display().to_string(),
                StoreIoOperation::OpenTemporary,
                error,
            )
        })?;
    io::Write::write_all(&mut file, bytes).map_err(|error| {
        io_error(
            temp_path.display().to_string(),
            StoreIoOperation::WriteTemporary,
            error,
        )
    })?;
    file.sync_all().map_err(|error| {
        io_error(
            temp_path.display().to_string(),
            StoreIoOperation::FlushTemporary,
            error,
        )
    })?;
    drop(file);

    let observed = fs::read(temp_path).map_err(|error| {
        io_error(
            temp_path.display().to_string(),
            StoreIoOperation::VerifyTemporary,
            error,
        )
    })?;
    if observed != bytes {
        return Err(StoreIoError::TemporaryVerificationMismatch {
            path: temp_path.display().to_string(),
        });
    }
    Ok(())
}

fn rename_temporary_artifact(temp_path: &Path, final_path: &Path) -> Result<(), StoreIoError> {
    fs::rename(temp_path, final_path).map_err(|error| {
        io_error(
            final_path.display().to_string(),
            StoreIoOperation::Rename,
            error,
        )
    })
}

#[cfg(windows)]
fn flush_directory(_directory: &Path) -> Result<(), StoreIoError> {
    Ok(())
}

#[cfg(not(windows))]
fn flush_directory(directory: &Path) -> Result<(), StoreIoError> {
    let directory_file = match fs::File::open(directory) {
        Ok(file) => file,
        Err(error) if is_directory_sync_unsupported(&error) => return Ok(()),
        Err(error) => {
            return Err(io_error(
                directory.display().to_string(),
                StoreIoOperation::FlushDirectory,
                error,
            ));
        }
    };
    match directory_file.sync_all() {
        Ok(()) => Ok(()),
        Err(error) if is_directory_sync_unsupported(&error) => Ok(()),
        Err(error) => Err(io_error(
            directory.display().to_string(),
            StoreIoOperation::FlushDirectory,
            error,
        )),
    }
}

#[cfg(not(windows))]
fn is_directory_sync_unsupported(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput
    )
}

fn io_error(
    path: impl Into<String>,
    operation: StoreIoOperation,
    error: io::Error,
) -> StoreIoError {
    StoreIoError::Io {
        path: path.into(),
        operation,
        kind: error.kind(),
        message: error.to_string(),
    }
}

fn parse_canonical_json_artifact(text: &str, path: &str) -> Result<CanonicalJson, StoreIoError> {
    let mut parser = CanonicalJsonParser::new(text, path);
    let value = parser.parse_artifact()?;
    if canonical_json_string(&value) != text {
        return Err(StoreIoError::NonCanonicalJson {
            path: path.to_owned(),
            location: ArtifactTextLocation {
                byte_offset: 0,
                line: 1,
                column: 1,
            },
        });
    }
    Ok(value)
}

struct CanonicalJsonParser<'a> {
    text: &'a str,
    path: &'a str,
    position: usize,
}

impl<'a> CanonicalJsonParser<'a> {
    fn new(text: &'a str, path: &'a str) -> Self {
        Self {
            text,
            path,
            position: 0,
        }
    }

    fn parse_artifact(&mut self) -> Result<CanonicalJson, StoreIoError> {
        let value = self.parse_value()?;
        if self.take_byte(b'\n') {
            if self.position == self.text.len() {
                Ok(value)
            } else {
                Err(self.error_at(self.position, "unexpected content after final newline"))
            }
        } else {
            Err(self.error_at(self.position, "expected final newline"))
        }
    }

    fn parse_value(&mut self) -> Result<CanonicalJson, StoreIoError> {
        match self.peek_byte() {
            Some(b'n') => self.parse_literal("null", CanonicalJson::Null),
            Some(b't') => self.parse_literal("true", CanonicalJson::Bool(true)),
            Some(b'f') => self.parse_literal("false", CanonicalJson::Bool(false)),
            Some(b'"') => self.parse_string().map(CanonicalJson::String),
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_object(),
            Some(b'-' | b'0'..=b'9') => self.parse_integer().map(CanonicalJson::Integer),
            Some(_) => Err(self.error_at(self.position, "expected JSON value")),
            None => Err(self.error_at(self.position, "expected JSON value")),
        }
    }

    fn parse_literal(
        &mut self,
        literal: &str,
        value: CanonicalJson,
    ) -> Result<CanonicalJson, StoreIoError> {
        if self.text[self.position..].starts_with(literal) {
            self.position += literal.len();
            Ok(value)
        } else {
            Err(self.error_at(self.position, "malformed literal"))
        }
    }

    fn parse_integer(&mut self) -> Result<i64, StoreIoError> {
        let start = self.position;
        if self.take_byte(b'-') && self.peek_byte().is_none() {
            return Err(self.error_at(start, "malformed integer"));
        }

        match self.peek_byte() {
            Some(b'0') => {
                self.position += 1;
                if matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                    return Err(self.error_at(start, "integer must use canonical spelling"));
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                    self.position += 1;
                }
            }
            _ => return Err(self.error_at(start, "malformed integer")),
        }

        self.text[start..self.position]
            .parse::<i64>()
            .map_err(|_| self.error_at(start, "integer is outside i64 range"))
    }

    fn parse_string(&mut self) -> Result<String, StoreIoError> {
        let start = self.position;
        self.expect_byte(b'"', "expected string")?;
        let mut value = String::new();
        while let Some(byte) = self.peek_byte() {
            match byte {
                b'"' => {
                    self.position += 1;
                    return Ok(value);
                }
                b'\\' => {
                    self.position += 1;
                    value.push(self.parse_escape()?);
                }
                0x00..=0x1f => {
                    return Err(self.error_at(self.position, "unescaped control character"));
                }
                _ => {
                    let character = self.text[self.position..]
                        .chars()
                        .next()
                        .expect("peeked byte implies a character");
                    value.push(character);
                    self.position += character.len_utf8();
                }
            }
        }
        Err(self.error_at(start, "unterminated string"))
    }

    fn parse_escape(&mut self) -> Result<char, StoreIoError> {
        let escape_position = self.position.saturating_sub(1);
        let Some(byte) = self.peek_byte() else {
            return Err(self.error_at(escape_position, "unterminated escape"));
        };
        self.position += 1;
        match byte {
            b'"' => Ok('"'),
            b'\\' => Ok('\\'),
            b'b' => Ok('\u{0008}'),
            b't' => Ok('\t'),
            b'n' => Ok('\n'),
            b'f' => Ok('\u{000c}'),
            b'r' => Ok('\r'),
            b'u' => self.parse_unicode_escape(escape_position),
            _ => Err(self.error_at(escape_position, "unsupported string escape")),
        }
    }

    fn parse_unicode_escape(&mut self, escape_position: usize) -> Result<char, StoreIoError> {
        let end = self.position + 4;
        let Some(digits) = self.text.get(self.position..end) else {
            return Err(self.error_at(escape_position, "truncated unicode escape"));
        };
        if digits.len() != 4
            || !digits
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(self.error_at(escape_position, "malformed unicode escape"));
        }
        self.position = end;
        let code = u32::from_str_radix(digits, 16)
            .map_err(|_| self.error_at(escape_position, "malformed unicode escape"))?;
        if code > 0x1f {
            return Err(self.error_at(
                escape_position,
                "unicode escape is not canonical for non-control characters",
            ));
        }
        char::from_u32(code).ok_or_else(|| self.error_at(escape_position, "invalid unicode escape"))
    }

    fn parse_array(&mut self) -> Result<CanonicalJson, StoreIoError> {
        self.expect_byte(b'[', "expected array")?;
        let mut values = Vec::new();
        if self.take_byte(b']') {
            return Ok(CanonicalJson::Array(values));
        }
        loop {
            values.push(self.parse_value()?);
            if self.take_byte(b']') {
                return Ok(CanonicalJson::Array(values));
            }
            self.expect_byte(b',', "expected array separator")?;
        }
    }

    fn parse_object(&mut self) -> Result<CanonicalJson, StoreIoError> {
        self.expect_byte(b'{', "expected object")?;
        let mut fields = BTreeMap::new();
        if self.take_byte(b'}') {
            return Ok(CanonicalJson::Object(fields));
        }
        loop {
            let key_position = self.position;
            let key = self.parse_string()?;
            self.expect_byte(b':', "expected object key separator")?;
            let value = self.parse_value()?;
            if fields.insert(key.clone(), value).is_some() {
                return Err(self.error_at(key_position, &format!("duplicate object key `{key}`")));
            }
            if self.take_byte(b'}') {
                return Ok(CanonicalJson::Object(fields));
            }
            self.expect_byte(b',', "expected object separator")?;
        }
    }

    fn expect_byte(&mut self, expected: u8, reason: &str) -> Result<(), StoreIoError> {
        if self.take_byte(expected) {
            Ok(())
        } else {
            Err(self.error_at(self.position, reason))
        }
    }

    fn take_byte(&mut self, expected: u8) -> bool {
        if self.peek_byte() == Some(expected) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    fn peek_byte(&self) -> Option<u8> {
        self.text.as_bytes().get(self.position).copied()
    }

    fn error_at(&self, byte_offset: usize, reason: &str) -> StoreIoError {
        StoreIoError::CorruptCanonicalJson {
            path: self.path.to_owned(),
            location: location_for_text(self.text, byte_offset),
            reason: reason.to_owned(),
        }
    }
}

fn location_for_byte_prefix(bytes: &[u8]) -> ArtifactTextLocation {
    let text = std::str::from_utf8(bytes).unwrap_or("");
    location_for_text(text, bytes.len())
}

fn location_for_text(text: &str, byte_offset: usize) -> ArtifactTextLocation {
    let bounded_offset = byte_offset.min(text.len());
    let mut line = 1;
    let mut column = 1;
    for character in text[..bounded_offset].chars() {
        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    ArtifactTextLocation {
        byte_offset: bounded_offset,
        line,
        column,
    }
}

fn write_canonical_json(value: &CanonicalJson, output: &mut String, excluded_paths: &[&[String]]) {
    match value {
        CanonicalJson::Null => output.push_str("null"),
        CanonicalJson::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
        CanonicalJson::Integer(value) => output.push_str(&value.to_string()),
        CanonicalJson::String(value) => write_json_string(value, output),
        CanonicalJson::Array(values) => {
            output.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_canonical_json(value, output, &[]);
            }
            output.push(']');
        }
        CanonicalJson::Object(fields) => {
            output.push('{');
            let mut first = true;
            for (key, value) in fields {
                let matching_paths = excluded_paths
                    .iter()
                    .filter_map(|path| path.split_first().filter(|(head, _)| *head == key))
                    .map(|(_, tail)| tail)
                    .collect::<Vec<_>>();
                if matching_paths.iter().any(|path| path.is_empty()) {
                    continue;
                }
                if !first {
                    output.push(',');
                }
                first = false;
                write_json_string(key, output);
                output.push(':');
                write_canonical_json(value, output, &matching_paths);
            }
            output.push('}');
        }
    }
}

fn write_json_string(value: &str, output: &mut String) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\t' => output.push_str("\\t"),
            '\n' => output.push_str("\\n"),
            '\u{0c}' => output.push_str("\\f"),
            '\r' => output.push_str("\\r"),
            '\u{00}'..='\u{1f}' => push_control_escape(character, output),
            _ => output.push(character),
        }
    }
    output.push('"');
}

fn push_control_escape(character: char, output: &mut String) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let code = character as usize;
    output.push_str("\\u00");
    output.push(HEX[(code >> 4) & 0xf] as char);
    output.push(HEX[code & 0xf] as char);
}

fn push_frame_part(output: &mut String, label: &str, value: &str) {
    output.push_str(label);
    output.push(':');
    output.push_str(&value.len().to_string());
    output.push(':');
    output.push_str(value);
    output.push('\n');
}

fn display_artifact_path(context: &SchemaVersionErrorContext) -> String {
    context
        .artifact_path()
        .map(|path| format!(" at `{path}`"))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
