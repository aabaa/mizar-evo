//! Regenerable, payload-free postings over authenticated owner occurrences.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::Arc,
};

use mizar_artifact::store::{
    CanonicalJson, PublishedArtifactPath, PublishedArtifactReadOptions, SchemaVersion,
    artifact_hash_domain, read_published_artifact, write_published_artifact,
};

/// Owner-issued retrieval keys; these strings do not establish semantic equality.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum LibraryKey {
    /// Original owner identity.
    Origin(String),
    /// Fully qualified exported name.
    Fqn(String),
    /// Owner-local label.
    Label(String),
    /// Owner-issued type association.
    Type(String),
    /// Owner-issued symbol association.
    Symbol(String),
    /// Owner-context-bound structural association.
    Structure(String),
}

/// A payload-free original occurrence; consumers retrieve payloads from their owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryIndexRow {
    /// Authenticated original owner identity.
    pub origin: String,
    /// Owner-local occurrence number.
    pub occurrence: u64,
    /// Complete supported retrieval associations supplied by the owner.
    pub keys: Vec<LibraryKey>,
}

/// Immutable module rows and postings, suitable for sharing between import views.
#[derive(Debug, Clone)]
pub struct LibraryIndexSegment {
    binding: CanonicalJson,
    rows: Vec<LibraryIndexRow>,
    postings: BTreeMap<LibraryKey, Vec<usize>>,
}

impl LibraryIndexSegment {
    /// Builds postings from complete authenticated owner input.
    pub fn new(binding: CanonicalJson, rows: Vec<LibraryIndexRow>) -> Self {
        Self::from_rows(binding, canonical_rows(rows))
    }

    fn from_rows(binding: CanonicalJson, rows: Vec<LibraryIndexRow>) -> Self {
        let mut postings = BTreeMap::<_, Vec<_>>::new();
        for (index, row) in rows.iter().enumerate() {
            for key in &row.keys {
                postings.entry(key.clone()).or_default().push(index);
            }
        }
        Self {
            binding,
            rows,
            postings,
        }
    }

    /// Loads verified postings or regenerates them. The root/path must designate
    /// derived cache storage, never publication inputs. IO failure only costs reuse.
    /// `binding` includes complete owner/publication/dependency/schema/toolchain/policy
    /// context; the caller authenticates it and supplies all current owner rows.
    pub fn read_or_build(
        root: &Path,
        path: &PublishedArtifactPath,
        binding: CanonicalJson,
        rows: Vec<LibraryIndexRow>,
    ) -> (Self, bool) {
        let rows = canonical_rows(rows);
        if let Ok(read) =
            read_published_artifact(root, path, PublishedArtifactReadOptions::default())
            && let Some(segment) = Self::verified(read.value, &binding, &rows)
        {
            return (segment, true);
        }
        let segment = Self::from_rows(binding, rows);
        let domain = artifact_hash_domain("mizar-cache/library-index", SchemaVersion::new(1, 0));
        let _ = write_published_artifact(root, path, &segment.encoded(), &domain, &[]);
        (segment, false)
    }

    /// Returns deterministic original occurrences visible in this import view.
    pub fn query(&self, key: &LibraryKey, visible: &BTreeSet<String>) -> Vec<&LibraryIndexRow> {
        self.postings
            .get(key)
            .into_iter()
            .flatten()
            .filter_map(|&index| {
                let row = &self.rows[index];
                visible.contains(&row.origin).then_some(row)
            })
            .collect()
    }

    /// Searches fully qualified names and labels; other key kinds are excluded.
    pub fn prefix(&self, prefix: &str, visible: &BTreeSet<String>) -> Vec<&LibraryIndexRow> {
        let mut indexes = BTreeSet::new();
        for start in [
            LibraryKey::Fqn(prefix.to_owned()),
            LibraryKey::Label(prefix.to_owned()),
        ] {
            for (key, values) in self.postings.range(start.clone()..) {
                let matches = match (&start, key) {
                    (LibraryKey::Fqn(_), LibraryKey::Fqn(value))
                    | (LibraryKey::Label(_), LibraryKey::Label(value)) => value.starts_with(prefix),
                    _ => false,
                };
                if !matches {
                    break;
                }
                indexes.extend(values.iter().copied());
            }
        }
        indexes
            .into_iter()
            .filter_map(|index| {
                let row = &self.rows[index];
                visible.contains(&row.origin).then_some(row)
            })
            .collect()
    }

    fn encoded(&self) -> CanonicalJson {
        CanonicalJson::Array(vec![
            CanonicalJson::string("mizar-cache/library-index/v1"),
            self.binding.clone(),
            rows_json(&self.rows),
            CanonicalJson::array(self.postings.iter().map(|(key, indexes)| {
                CanonicalJson::Array(vec![
                    key_json(key),
                    CanonicalJson::array(
                        indexes
                            .iter()
                            .map(|index| CanonicalJson::string(index.to_string())),
                    ),
                ])
            })),
        ])
    }

    fn verified(
        value: CanonicalJson,
        binding: &CanonicalJson,
        rows: &[LibraryIndexRow],
    ) -> Option<Self> {
        let CanonicalJson::Array(mut fields) = value else {
            return None;
        };
        if fields.len() != 4 {
            return None;
        }
        let CanonicalJson::Array(entries) = fields.pop()? else {
            return None;
        };
        if fields.pop()? != rows_json(rows)
            || fields.pop()?.ne(binding)
            || fields.pop()? != CanonicalJson::string("mizar-cache/library-index/v1")
        {
            return None;
        }
        let mut postings = BTreeMap::new();
        let mut count = 0usize;
        for entry in entries {
            let CanonicalJson::Array(mut pair) = entry else {
                return None;
            };
            if pair.len() != 2 {
                return None;
            }
            let CanonicalJson::Array(values) = pair.pop()? else {
                return None;
            };
            let key = decode_key(pair.pop()?)?;
            let mut indexes = Vec::new();
            for value in values {
                let CanonicalJson::String(value) = value else {
                    return None;
                };
                let index: usize = value.parse().ok()?;
                if indexes.last().is_some_and(|last| *last >= index)
                    || !rows.get(index)?.keys.contains(&key)
                {
                    return None;
                }
                indexes.push(index);
            }
            if indexes.is_empty() {
                return None;
            }
            count = count.checked_add(indexes.len())?;
            if postings.insert(key, indexes).is_some() {
                return None;
            }
        }
        // Every posting is a unique true association. Equality of cardinalities
        // proves completeness without constructing another posting table on a hit.
        if count != rows.iter().map(|row| row.keys.len()).sum::<usize>() {
            return None;
        }
        Some(Self {
            binding: binding.clone(),
            rows: rows.to_vec(),
            postings,
        })
    }
}

/// An immutable library shared by generation-local replacement/tombstone views.
#[derive(Debug, Clone)]
pub struct LibraryIndex {
    generation: u64,
    baseline: Arc<BTreeMap<String, Arc<LibraryIndexSegment>>>,
    dependencies: Arc<BTreeMap<String, BTreeSet<String>>>,
    overlay: BTreeMap<String, Option<Arc<LibraryIndexSegment>>>,
    overlay_dependencies: BTreeMap<String, BTreeSet<String>>,
}

impl LibraryIndex {
    /// Installs authenticated immutable modules and their complete search
    /// dependencies, including modules searched unsuccessfully.
    pub fn new(
        generation: u64,
        baseline: BTreeMap<String, Arc<LibraryIndexSegment>>,
        dependencies: BTreeMap<String, BTreeSet<String>>,
    ) -> Self {
        Self {
            generation,
            baseline: Arc::new(baseline),
            dependencies: Arc::new(dependencies),
            overlay: BTreeMap::new(),
            overlay_dependencies: BTreeMap::new(),
        }
    }

    /// Replaces or masks a module and invalidates transitive dependents. Stale
    /// generation writes are refused; unrelated baseline segments remain shared.
    pub fn replace(
        &mut self,
        generation: u64,
        module: String,
        segment: Option<Arc<LibraryIndexSegment>>,
        dependencies: BTreeSet<String>,
    ) -> bool {
        if generation != self.generation {
            return false;
        }
        let mut affected = BTreeSet::from([module.clone()]);
        loop {
            let previous = affected.len();
            for owner in self
                .dependencies
                .keys()
                .chain(self.overlay_dependencies.keys())
            {
                let dependencies = self
                    .overlay_dependencies
                    .get(owner)
                    .or_else(|| self.dependencies.get(owner));
                if dependencies.is_some_and(|dependencies| !dependencies.is_disjoint(&affected)) {
                    affected.insert(owner.clone());
                }
            }
            if previous == affected.len() {
                break;
            }
        }
        for owner in affected {
            self.overlay.insert(owner, None);
        }
        self.overlay.insert(module.clone(), segment);
        self.overlay_dependencies.insert(module, dependencies);
        true
    }

    /// Starts a newer view of the same authenticated immutable library, dropping
    /// all prior overlay rows, tombstones and dependency edits.
    pub fn reset(&mut self, generation: u64) -> bool {
        if generation <= self.generation {
            return false;
        }
        self.generation = generation;
        self.overlay.clear();
        self.overlay_dependencies.clear();
        true
    }

    /// Returns the current immutable segment; tombstones hide baseline modules.
    pub fn segment(&self, module: &str) -> Option<&Arc<LibraryIndexSegment>> {
        self.overlay
            .get(module)
            .map_or_else(|| self.baseline.get(module), Option::as_ref)
    }

    /// Queries the current library without copying module payloads or graphs.
    pub fn query(&self, key: &LibraryKey, visible: &BTreeSet<String>) -> Vec<&LibraryIndexRow> {
        self.collect(|segment| segment.query(key, visible))
    }

    /// Searches name and label prefixes in the current generation.
    pub fn prefix(&self, prefix: &str, visible: &BTreeSet<String>) -> Vec<&LibraryIndexRow> {
        self.collect(|segment| segment.prefix(prefix, visible))
    }

    fn collect<'a>(
        &'a self,
        query: impl Fn(&'a LibraryIndexSegment) -> Vec<&'a LibraryIndexRow>,
    ) -> Vec<&'a LibraryIndexRow> {
        let modules: BTreeSet<_> = self.baseline.keys().chain(self.overlay.keys()).collect();
        let mut rows = BTreeMap::new();
        for module in modules {
            if let Some(segment) = self.segment(module) {
                for row in query(segment) {
                    rows.entry((&row.origin, row.occurrence)).or_insert(row);
                }
            }
        }
        rows.into_values().collect()
    }
}

fn canonical_rows(rows: Vec<LibraryIndexRow>) -> Vec<LibraryIndexRow> {
    let mut entries = BTreeMap::<_, BTreeSet<_>>::new();
    for row in rows {
        let keys = entries
            .entry((row.origin.clone(), row.occurrence))
            .or_default();
        keys.insert(LibraryKey::Origin(row.origin));
        keys.extend(row.keys);
    }
    entries
        .into_iter()
        .map(|((origin, occurrence), keys)| LibraryIndexRow {
            origin,
            occurrence,
            keys: keys.into_iter().collect(),
        })
        .collect()
}

fn rows_json(rows: &[LibraryIndexRow]) -> CanonicalJson {
    CanonicalJson::array(rows.iter().map(|row| {
        CanonicalJson::Array(vec![
            CanonicalJson::string(&row.origin),
            CanonicalJson::string(row.occurrence.to_string()),
            CanonicalJson::array(row.keys.iter().map(key_json)),
        ])
    }))
}

fn key_json(key: &LibraryKey) -> CanonicalJson {
    let (kind, value) = match key {
        LibraryKey::Origin(value) => (0, value),
        LibraryKey::Fqn(value) => (1, value),
        LibraryKey::Label(value) => (2, value),
        LibraryKey::Type(value) => (3, value),
        LibraryKey::Symbol(value) => (4, value),
        LibraryKey::Structure(value) => (5, value),
    };
    CanonicalJson::Array(vec![
        CanonicalJson::Integer(kind),
        CanonicalJson::string(value),
    ])
}

fn decode_key(value: CanonicalJson) -> Option<LibraryKey> {
    let CanonicalJson::Array(mut pair) = value else {
        return None;
    };
    if pair.len() != 2 {
        return None;
    }
    let CanonicalJson::String(value) = pair.pop()? else {
        return None;
    };
    Some(match pair.pop()? {
        CanonicalJson::Integer(0) => LibraryKey::Origin(value),
        CanonicalJson::Integer(1) => LibraryKey::Fqn(value),
        CanonicalJson::Integer(2) => LibraryKey::Label(value),
        CanonicalJson::Integer(3) => LibraryKey::Type(value),
        CanonicalJson::Integer(4) => LibraryKey::Symbol(value),
        CanonicalJson::Integer(5) => LibraryKey::Structure(value),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
