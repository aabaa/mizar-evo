use crate::raw_lexer::{
    RawTokenKind, RawTokenStream, is_constructor_name_spelling, is_identifier,
    is_identifier_continue, is_identifier_start, is_user_symbol_spelling,
};
use crate::scope_skeleton::{LexicalBlockKind, build_scope_skeleton};
use crate::source::{SourcePos, SourceSpan};
use crate::tables::{
    RESERVED_SYMBOLS, RESERVED_WORDS, ReservedSymbolTable, ReservedWordTable, is_reserved_symbol,
    is_reserved_word,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ModuleId(pub String);

impl ModuleId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SymbolId(pub String);

impl SymbolId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ExportRank(pub u32);

impl ExportRank {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum UserSymbolKind {
    Functor,
    Predicate,
    Mode,
    Attribute,
    Structure,
    Selector,
    Constructor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserSymbolArity {
    pub minimum: u16,
    pub maximum: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UserSymbolKindSet(u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LexicalSummaryFingerprint(pub u64);

impl LexicalSummaryFingerprint {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LexicalEnvironmentFingerprint(pub u64);

impl LexicalEnvironmentFingerprint {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedImport {
    pub module_id: ModuleId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleLexicalSummary {
    pub module_id: ModuleId,
    pub exported_symbols: Vec<ExportedSymbolShape>,
    pub fingerprint: LexicalSummaryFingerprint,
}

impl ModuleLexicalSummary {
    /// Validates and canonicalizes lexical shapes, retaining duplicates and provenance.
    /// Computes lexical change detection only, not export or cache acceptance.
    pub fn from_exported_symbols(
        module_id: ModuleId,
        mut exported_symbols: Vec<ExportedSymbolShape>,
    ) -> Option<Self> {
        exported_symbols.sort_by(|left, right| {
            let operator_key = |operator: Option<ExportedOperatorMetadata>| {
                operator.map(|operator| {
                    (
                        operator_fixity_tag(operator.fixity),
                        operator_associativity_sort_key(operator.fixity),
                        operator.precedence,
                    )
                })
            };
            left.spelling
                .cmp(&right.spelling)
                .then_with(|| left.source_module.cmp(&right.source_module))
                .then_with(|| left.symbol_id.cmp(&right.symbol_id))
                .then_with(|| left.kind.cmp(&right.kind))
                .then_with(|| left.arity.cmp(&right.arity))
                .then_with(|| left.export_rank.cmp(&right.export_rank))
                .then_with(|| operator_key(left.operator).cmp(&operator_key(right.operator)))
        });
        let mut fingerprint = StableFingerprint::new();
        fingerprint.write_str("mizar-lexer.module-lexical-summary.v1");
        fingerprint.write_str(module_id.as_str());
        fingerprint.write_usize(exported_symbols.len());
        for shape in &exported_symbols {
            validate_exported_symbol_shape(shape).ok()?;
            let bytes = shape.canonical_bytes()?;
            fingerprint.write_usize(bytes.len());
            for byte in bytes {
                fingerprint.write_byte(byte);
            }
        }
        Some(Self {
            module_id,
            exported_symbols,
            fingerprint: LexicalSummaryFingerprint(fingerprint.finish()),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportedSymbolShape {
    pub spelling: String,
    pub symbol_id: SymbolId,
    pub source_module: ModuleId,
    pub export_rank: ExportRank,
    pub kind: UserSymbolKind,
    pub arity: UserSymbolArity,
    pub operator: Option<ExportedOperatorMetadata>,
}

const EXPORTED_SYMBOL_STORAGE_SCHEMA: &str = "mizar-lexer/exported-symbol/v1";
const EXPORTED_SYMBOL_STORAGE_MAX_BYTES: usize = 1024 * 1024;

impl ExportedSymbolShape {
    /// Encodes bounded producer storage; lexical validity is checked elsewhere.
    pub fn canonical_bytes(&self) -> Option<Vec<u8>> {
        let bytes = serde_json::to_vec(&(EXPORTED_SYMBOL_STORAGE_SCHEMA, self)).ok()?;
        (bytes.len() <= EXPORTED_SYMBOL_STORAGE_MAX_BYTES).then_some(bytes)
    }

    /// Decodes only bounded, byte-for-byte canonical storage; lexical validity is checked elsewhere.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > EXPORTED_SYMBOL_STORAGE_MAX_BYTES {
            return None;
        }
        let (schema, shape) = serde_json::from_slice::<(String, Self)>(bytes).ok()?;
        if schema != EXPORTED_SYMBOL_STORAGE_SCHEMA {
            return None;
        }
        if shape.canonical_bytes()?.as_slice() != bytes {
            return None;
        }
        Some(shape)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveLexicalEnvironment {
    pub reserved_words: ReservedWordTable,
    pub reserved_symbols: ReservedSymbolTable,
    pub user_symbols: UserSymbolIndex,
    pub fingerprint: LexicalEnvironmentFingerprint,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LocalLexicalDeclarations {
    pub user_symbols: Vec<LocalUserSymbolDeclaration>,
    pub operator_declarations: Vec<LocalOperatorDeclaration>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalUserSymbolDeclaration {
    pub spelling: String,
    pub symbol_id: SymbolId,
    pub source_module: ModuleId,
    pub export_rank: ExportRank,
    pub kind: UserSymbolKind,
    pub arity: UserSymbolArity,
    pub operator: Option<ExportedOperatorMetadata>,
    pub declared_at: SourceSpan,
    pub activation_start: SourcePos,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalOperatorDeclaration {
    pub spelling: String,
    pub source_module: ModuleId,
    pub declared_at: SourceSpan,
    pub activation_start: SourcePos,
    pub operator: Option<ExportedOperatorMetadata>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveOperatorMetadata {
    pub spelling: String,
    pub source_module: ModuleId,
    pub declared_at: SourceSpan,
    pub activation_start: SourcePos,
    pub operator: ExportedOperatorMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UserSymbolIndex {
    symbols_by_spelling: BTreeMap<String, Vec<UserSymbolCandidate>>,
    trie_root: UserSymbolTrieNode,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct UserSymbolTrieNode {
    children: BTreeMap<u8, UserSymbolTrieNode>,
    candidates: Vec<UserSymbolCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSymbolCandidate {
    pub spelling: String,
    pub symbol_id: SymbolId,
    pub source_module: ModuleId,
    pub imported_module: ModuleId,
    pub import_ordinal: usize,
    pub export_rank: ExportRank,
    pub kind: UserSymbolKind,
    pub arity: UserSymbolArity,
    pub operator: Option<ExportedOperatorMetadata>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportedOperatorMetadata {
    pub fixity: ExportedOperatorFixity,
    pub precedence: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportedOperatorFixity {
    Prefix,
    Infix(ExportedOperatorAssociativity),
    Postfix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportedOperatorAssociativity {
    Left,
    Right,
    NonAssociative,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LexicalEnvironmentError {
    MissingModuleSummary {
        module_id: ModuleId,
    },
    InconsistentDuplicateSummary {
        module_id: ModuleId,
    },
    InvalidUserSymbolSpelling {
        spelling: String,
        module_id: ModuleId,
    },
    InvalidConstructorNameSpelling {
        spelling: String,
        module_id: ModuleId,
        kind: UserSymbolKind,
    },
    InvalidUserSymbolArity {
        spelling: String,
        module_id: ModuleId,
        arity: UserSymbolArity,
    },
    InvalidOperatorMetadata {
        spelling: String,
        module_id: ModuleId,
        kind: UserSymbolKind,
        arity: UserSymbolArity,
        operator: ExportedOperatorMetadata,
    },
    UnsupportedLexicalEntryKind {
        spelling: String,
        module_id: ModuleId,
        kind: UserSymbolKind,
    },
    ReservedWordCollision {
        spelling: String,
        module_id: ModuleId,
    },
    ReservedSymbolCollision {
        spelling: String,
        module_id: ModuleId,
    },
    UserSymbolImportConflict {
        spelling: String,
        earlier_import: ModuleId,
        later_import: ModuleId,
    },
}

impl fmt::Display for LexicalEnvironmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingModuleSummary { module_id } => {
                write!(f, "missing lexical summary for module `{}`", module_id.0)
            }
            Self::InconsistentDuplicateSummary { module_id } => {
                write!(
                    f,
                    "inconsistent duplicate lexical summary for module `{}`",
                    module_id.0
                )
            }
            Self::InvalidUserSymbolSpelling {
                spelling,
                module_id,
            } => write!(
                f,
                "invalid user symbol spelling `{spelling}` exported by module `{}`",
                module_id.0
            ),
            Self::InvalidConstructorNameSpelling {
                spelling,
                module_id,
                kind,
            } => write!(
                f,
                "invalid constructor name spelling `{spelling}` for {:?} exported by module `{}`",
                kind, module_id.0
            ),
            Self::InvalidUserSymbolArity {
                spelling,
                module_id,
                arity,
            } => write!(
                f,
                "invalid arity {:?} for user symbol `{spelling}` exported by module `{}`",
                arity, module_id.0
            ),
            Self::InvalidOperatorMetadata {
                spelling,
                module_id,
                kind,
                arity,
                operator,
            } => write!(
                f,
                "invalid operator metadata {:?} for {:?} symbol `{spelling}` with arity {:?} exported by module `{}`",
                operator, kind, arity, module_id.0
            ),
            Self::UnsupportedLexicalEntryKind {
                spelling,
                module_id,
                kind,
            } => write!(
                f,
                "unsupported lexical entry kind {:?} for `{spelling}` exported by module `{}`",
                kind, module_id.0
            ),
            Self::ReservedWordCollision {
                spelling,
                module_id,
            } => write!(
                f,
                "user symbol `{spelling}` exported by module `{}` collides with a reserved word",
                module_id.0
            ),
            Self::ReservedSymbolCollision {
                spelling,
                module_id,
            } => write!(
                f,
                "user symbol `{spelling}` exported by module `{}` collides with a reserved symbol",
                module_id.0
            ),
            Self::UserSymbolImportConflict {
                spelling,
                earlier_import,
                later_import,
            } => write!(
                f,
                "user symbol `{spelling}` exported by module `{}` conflicts with earlier import from module `{}`",
                later_import.0, earlier_import.0
            ),
        }
    }
}

impl Error for LexicalEnvironmentError {}
impl UserSymbolKind {
    const fn tag(self) -> u8 {
        match self {
            Self::Functor => 0,
            Self::Predicate => 1,
            Self::Mode => 2,
            Self::Attribute => 3,
            Self::Structure => 4,
            Self::Selector => 5,
            Self::Constructor => 6,
        }
    }

    const fn bit(self) -> u16 {
        1 << self.tag()
    }
}

impl UserSymbolArity {
    pub const fn exact(value: u16) -> Self {
        Self {
            minimum: value,
            maximum: Some(value),
        }
    }

    pub const fn range(minimum: u16, maximum: u16) -> Self {
        Self {
            minimum,
            maximum: Some(maximum),
        }
    }

    pub const fn at_least(minimum: u16) -> Self {
        Self {
            minimum,
            maximum: None,
        }
    }

    fn is_valid(self) -> bool {
        self.maximum
            .map(|maximum| self.minimum <= maximum)
            .unwrap_or(true)
    }
}

impl UserSymbolKindSet {
    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn all() -> Self {
        Self(
            (1 << UserSymbolKind::Functor.tag())
                | (1 << UserSymbolKind::Predicate.tag())
                | (1 << UserSymbolKind::Mode.tag())
                | (1 << UserSymbolKind::Attribute.tag())
                | (1 << UserSymbolKind::Structure.tag())
                | (1 << UserSymbolKind::Selector.tag())
                | (1 << UserSymbolKind::Constructor.tag()),
        )
    }

    pub const fn only(kind: UserSymbolKind) -> Self {
        Self(kind.bit())
    }

    pub fn from_slice(kinds: &[UserSymbolKind]) -> Self {
        let mut set = Self::empty();
        for kind in kinds {
            set.insert(*kind);
        }
        set
    }

    pub fn insert(&mut self, kind: UserSymbolKind) {
        self.0 |= kind.bit();
    }

    pub fn contains(self, kind: UserSymbolKind) -> bool {
        self.0 & kind.bit() != 0
    }
}

pub fn build_lexical_environment(
    imports: &[ResolvedImport],
    summaries: &[ModuleLexicalSummary],
) -> Result<ActiveLexicalEnvironment, LexicalEnvironmentError> {
    let summaries_by_module = index_module_lexical_summaries(summaries)?;
    let mut user_symbols = UserSymbolIndex::default();
    let mut fingerprint = StableFingerprint::new();

    fingerprint.write_str("mizar-lexer.active-lexical-environment.v2");
    fingerprint.write_str("reserved-words");
    for word in RESERVED_WORDS {
        fingerprint.write_str(word);
    }
    fingerprint.write_str("reserved-symbols");
    for symbol in RESERVED_SYMBOLS {
        fingerprint.write_str(symbol);
    }

    for (import_ordinal, import) in imports.iter().enumerate() {
        let summary = summaries_by_module.get(&import.module_id).ok_or_else(|| {
            LexicalEnvironmentError::MissingModuleSummary {
                module_id: import.module_id.clone(),
            }
        })?;

        fingerprint.write_usize(import_ordinal);
        fingerprint.write_str(&import.module_id.0);
        fingerprint.write_u64(summary.fingerprint.0);

        for exported in &summary.exported_symbols {
            validate_exported_symbol_shape(exported)?;
            fingerprint.write_str(&exported.spelling);
            fingerprint.write_str(&exported.symbol_id.0);
            fingerprint.write_str(&exported.source_module.0);
            fingerprint.write_u64(u64::from(exported.export_rank.0));
            fingerprint.write_byte(exported.kind.tag());
            fingerprint.write_u64(u64::from(exported.arity.minimum));
            match exported.arity.maximum {
                Some(maximum) => {
                    fingerprint.write_byte(1);
                    fingerprint.write_u64(u64::from(maximum));
                }
                None => fingerprint.write_byte(0),
            }
            match exported.operator {
                Some(operator) => {
                    fingerprint.write_byte(1);
                    fingerprint.write_byte(operator_fixity_tag(operator.fixity));
                    if let ExportedOperatorFixity::Infix(associativity) = operator.fixity {
                        fingerprint.write_byte(operator_associativity_tag(associativity));
                    }
                    fingerprint.write_byte(operator.precedence);
                }
                None => fingerprint.write_byte(0),
            }

            user_symbols.insert(UserSymbolCandidate {
                spelling: exported.spelling.clone(),
                symbol_id: exported.symbol_id.clone(),
                source_module: exported.source_module.clone(),
                imported_module: import.module_id.clone(),
                import_ordinal,
                export_rank: exported.export_rank,
                kind: exported.kind,
                arity: exported.arity,
                operator: exported.operator,
            })?;
        }
    }

    Ok(ActiveLexicalEnvironment {
        reserved_words: RESERVED_WORDS,
        reserved_symbols: RESERVED_SYMBOLS,
        user_symbols,
        fingerprint: LexicalEnvironmentFingerprint(fingerprint.finish()),
    })
}

pub fn collect_local_lexical_declarations(
    raw: &RawTokenStream,
    current_module: ModuleId,
) -> LocalLexicalDeclarations {
    LocalDeclarationCollector::new(raw, current_module).collect()
}

impl ActiveLexicalEnvironment {
    pub fn reserved_word(&self, spelling: &str) -> Option<&'static str> {
        self.reserved_words
            .iter()
            .copied()
            .find(|word| *word == spelling)
    }

    pub fn reserved_symbol(&self, spelling: &str) -> Option<&'static str> {
        self.reserved_symbols
            .iter()
            .copied()
            .find(|symbol| *symbol == spelling)
    }

    pub fn user_symbol(&self, spelling: &str) -> Option<&UserSymbolCandidate> {
        self.user_symbols.visible_symbol(spelling)
    }

    pub fn visible_user_symbols(&self) -> Vec<&UserSymbolCandidate> {
        self.user_symbols.visible_symbols()
    }

    pub fn user_symbols_at(
        &self,
        spelling: &str,
        position: SourcePos,
        local_declarations: &LocalLexicalDeclarations,
    ) -> Vec<UserSymbolCandidate> {
        let mut candidates = self.user_symbols.visible_candidates(spelling);
        candidates.extend(local_declarations.user_symbols(spelling, position));
        sort_user_symbol_candidates(&mut candidates);
        candidates
    }

    pub fn visible_user_symbols_at(
        &self,
        position: SourcePos,
        local_declarations: &LocalLexicalDeclarations,
    ) -> Vec<UserSymbolCandidate> {
        let mut symbols = self
            .visible_user_symbols()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();
        symbols.extend(local_declarations.visible_user_symbols(position));
        sort_user_symbol_candidates(&mut symbols);
        symbols
    }

    pub fn operator_metadata_at(
        &self,
        spelling: &str,
        position: SourcePos,
        local_declarations: &LocalLexicalDeclarations,
    ) -> Vec<ActiveOperatorMetadata> {
        let mut metadata = self
            .visible_user_symbols()
            .into_iter()
            .filter(|candidate| candidate.spelling == spelling)
            .filter_map(imported_operator_metadata)
            .collect::<Vec<_>>();
        metadata.extend(local_declarations.operator_metadata(self, spelling, position));
        sort_operator_metadata(&mut metadata);
        dedup_operator_metadata(&mut metadata);
        metadata
    }

    pub fn visible_operator_metadata_at(
        &self,
        position: SourcePos,
        local_declarations: &LocalLexicalDeclarations,
    ) -> Vec<ActiveOperatorMetadata> {
        let mut metadata = self
            .visible_user_symbols()
            .into_iter()
            .filter_map(imported_operator_metadata)
            .collect::<Vec<_>>();
        metadata.extend(local_declarations.visible_operator_metadata(self, position));
        sort_operator_metadata(&mut metadata);
        dedup_operator_metadata(&mut metadata);
        metadata
    }

    pub fn longest_user_symbol_at(&self, input: &str, start: usize) -> Vec<UserSymbolCandidate> {
        self.user_symbols.longest_at(input, start)
    }

    pub fn longest_user_symbol_at_position(
        &self,
        input: &str,
        start: usize,
        position: SourcePos,
        local_declarations: &LocalLexicalDeclarations,
    ) -> Vec<UserSymbolCandidate> {
        let imported = self.longest_user_symbol_at(input, start);
        let local = local_declarations.longest_user_symbol_at(input, start, position);

        match (imported.first(), local.first()) {
            (None, None) => Vec::new(),
            (Some(_), None) => imported,
            (None, Some(_)) => local,
            (Some(imported_candidate), Some(local_candidate)) => {
                match imported_candidate
                    .spelling
                    .len()
                    .cmp(&local_candidate.spelling.len())
                {
                    std::cmp::Ordering::Greater => imported,
                    std::cmp::Ordering::Less => local,
                    std::cmp::Ordering::Equal => {
                        let mut candidates = imported;
                        candidates.extend(local);
                        sort_user_symbol_candidates(&mut candidates);
                        candidates
                    }
                }
            }
        }
    }
}
pub(crate) struct LocalSpellingIndex<'a> {
    nodes: Vec<LocalSpellingNode<'a>>,
}

#[derive(Default)]
struct LocalSpellingNode<'a> {
    children: BTreeMap<u8, usize>,
    declarations: Vec<&'a LocalUserSymbolDeclaration>,
}

impl<'a> LocalSpellingIndex<'a> {
    pub(crate) fn new(local: &'a LocalLexicalDeclarations) -> Self {
        let mut nodes = Vec::new();
        if local.user_symbols.is_empty() {
            return Self { nodes };
        }
        nodes.push(LocalSpellingNode::default());
        for declaration in &local.user_symbols {
            let mut node = 0;
            for byte in declaration.spelling.bytes() {
                node = if let Some(&child) = nodes[node].children.get(&byte) {
                    child
                } else {
                    let child = nodes.len();
                    nodes.push(LocalSpellingNode::default());
                    nodes[node].children.insert(byte, child);
                    child
                };
            }
            nodes[node].declarations.push(declaration);
        }
        Self { nodes }
    }

    fn matching_candidates(
        &self,
        input: &str,
        start: usize,
        visible: impl Fn(&LocalUserSymbolDeclaration) -> bool,
    ) -> Vec<UserSymbolCandidate> {
        let Some(mut node) = self.nodes.first() else {
            return Vec::new();
        };
        let Some(rest) = input.get(start..) else {
            return Vec::new();
        };
        let mut longest = &node.declarations;
        for byte in rest.bytes() {
            let Some(child) = node.children.get(&byte) else {
                break;
            };
            node = &self.nodes[*child];
            if node
                .declarations
                .iter()
                .any(|declaration| visible(declaration))
            {
                longest = &node.declarations;
            }
        }
        let mut candidates = longest
            .iter()
            .filter(|declaration| visible(declaration))
            .map(|declaration| declaration.candidate())
            .collect::<Vec<_>>();
        sort_user_symbol_candidates(&mut candidates);
        candidates
    }

    pub(crate) fn longest_at(
        &self,
        environment: &ActiveLexicalEnvironment,
        input: &str,
        start: usize,
        position: SourcePos,
    ) -> Vec<UserSymbolCandidate> {
        let mut imported = environment.longest_user_symbol_at(input, start);
        let local = self.matching_candidates(input, start, |declaration| {
            declaration.activation_start <= position
        });
        match (imported.first(), local.first()) {
            (_, None) => imported,
            (None, _) => local,
            (Some(left), Some(right)) => match left.spelling.len().cmp(&right.spelling.len()) {
                std::cmp::Ordering::Greater => imported,
                std::cmp::Ordering::Less => local,
                std::cmp::Ordering::Equal => {
                    imported.extend(local);
                    sort_user_symbol_candidates(&mut imported);
                    imported
                }
            },
        }
    }

    pub(crate) fn declared_at(
        &self,
        input: &str,
        start: usize,
        position: SourcePos,
    ) -> Vec<UserSymbolCandidate> {
        self.matching_candidates(input, start, |declaration| {
            declaration.declared_at.start == position
        })
    }
}

impl LocalLexicalDeclarations {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn user_symbols(&self, spelling: &str, position: SourcePos) -> Vec<UserSymbolCandidate> {
        let mut candidates = self
            .user_symbols
            .iter()
            .filter(|declaration| {
                declaration.spelling == spelling && declaration.activation_start <= position
            })
            .map(LocalUserSymbolDeclaration::candidate)
            .collect::<Vec<_>>();
        sort_user_symbol_candidates(&mut candidates);
        candidates
    }

    pub fn visible_user_symbols(&self, position: SourcePos) -> Vec<UserSymbolCandidate> {
        let mut candidates = self
            .user_symbols
            .iter()
            .filter(|declaration| declaration.activation_start <= position)
            .map(LocalUserSymbolDeclaration::candidate)
            .collect::<Vec<_>>();
        sort_user_symbol_candidates(&mut candidates);
        candidates
    }

    pub fn longest_user_symbol_at(
        &self,
        input: &str,
        start: usize,
        position: SourcePos,
    ) -> Vec<UserSymbolCandidate> {
        let Some(rest) = input.get(start..) else {
            return Vec::new();
        };

        let mut longest_len = 0;
        let mut candidates = Vec::new();
        for declaration in &self.user_symbols {
            if declaration.activation_start > position || !rest.starts_with(&declaration.spelling) {
                continue;
            }
            match declaration.spelling.len().cmp(&longest_len) {
                std::cmp::Ordering::Greater => {
                    longest_len = declaration.spelling.len();
                    candidates.clear();
                    candidates.push(declaration.candidate());
                }
                std::cmp::Ordering::Equal => candidates.push(declaration.candidate()),
                std::cmp::Ordering::Less => {}
            }
        }
        sort_user_symbol_candidates(&mut candidates);
        candidates
    }

    #[cfg(test)]
    pub(crate) fn declared_user_symbols_starting_at(
        &self,
        input: &str,
        start: usize,
        position: SourcePos,
    ) -> Vec<UserSymbolCandidate> {
        let Some(rest) = input.get(start..) else {
            return Vec::new();
        };

        let mut longest_len = 0;
        let mut candidates = Vec::new();
        for declaration in &self.user_symbols {
            if declaration.declared_at.start != position || !rest.starts_with(&declaration.spelling)
            {
                continue;
            }
            match declaration.spelling.len().cmp(&longest_len) {
                std::cmp::Ordering::Greater => {
                    longest_len = declaration.spelling.len();
                    candidates.clear();
                    candidates.push(declaration.candidate());
                }
                std::cmp::Ordering::Equal => candidates.push(declaration.candidate()),
                std::cmp::Ordering::Less => {}
            }
        }
        sort_user_symbol_candidates(&mut candidates);
        candidates
    }

    pub fn operator_metadata(
        &self,
        environment: &ActiveLexicalEnvironment,
        spelling: &str,
        position: SourcePos,
    ) -> Vec<ActiveOperatorMetadata> {
        let mut metadata = self
            .user_symbols
            .iter()
            .filter(|declaration| {
                declaration.spelling == spelling && declaration.activation_start <= position
            })
            .filter_map(LocalUserSymbolDeclaration::active_metadata)
            .collect::<Vec<_>>();
        metadata.extend(
            self.operator_declarations
                .iter()
                .filter(|declaration| {
                    declaration.spelling == spelling && declaration.activation_start <= position
                })
                .filter_map(|declaration| declaration.active_metadata(environment, self)),
        );
        sort_operator_metadata(&mut metadata);
        dedup_operator_metadata(&mut metadata);
        metadata
    }

    pub fn visible_operator_metadata(
        &self,
        environment: &ActiveLexicalEnvironment,
        position: SourcePos,
    ) -> Vec<ActiveOperatorMetadata> {
        let mut metadata = self
            .user_symbols
            .iter()
            .filter(|declaration| declaration.activation_start <= position)
            .filter_map(LocalUserSymbolDeclaration::active_metadata)
            .collect::<Vec<_>>();
        metadata.extend(
            self.operator_declarations
                .iter()
                .filter(|declaration| declaration.activation_start <= position)
                .filter_map(|declaration| declaration.active_metadata(environment, self)),
        );
        sort_operator_metadata(&mut metadata);
        dedup_operator_metadata(&mut metadata);
        metadata
    }
}

impl LocalUserSymbolDeclaration {
    fn candidate(&self) -> UserSymbolCandidate {
        UserSymbolCandidate {
            spelling: self.spelling.clone(),
            symbol_id: self.symbol_id.clone(),
            source_module: self.source_module.clone(),
            imported_module: self.source_module.clone(),
            import_ordinal: usize::MAX,
            export_rank: self.export_rank,
            kind: self.kind,
            arity: self.arity,
            operator: self.operator,
        }
    }

    fn active_metadata(&self) -> Option<ActiveOperatorMetadata> {
        Some(ActiveOperatorMetadata {
            spelling: self.spelling.clone(),
            source_module: self.source_module.clone(),
            declared_at: self.declared_at,
            activation_start: self.activation_start,
            operator: self.operator?,
        })
    }
}

impl LocalOperatorDeclaration {
    fn active_metadata(
        &self,
        environment: &ActiveLexicalEnvironment,
        local_declarations: &LocalLexicalDeclarations,
    ) -> Option<ActiveOperatorMetadata> {
        let operator = self.operator?;
        let expected_arity = operator_arity(operator.fixity);
        let has_active_functor = environment
            .user_symbols_at(&self.spelling, self.declared_at.start, local_declarations)
            .into_iter()
            .any(|candidate| {
                candidate.kind == UserSymbolKind::Functor && candidate.arity == expected_arity
            });
        if !has_active_functor {
            return None;
        }

        Some(ActiveOperatorMetadata {
            spelling: self.spelling.clone(),
            source_module: self.source_module.clone(),
            declared_at: self.declared_at,
            activation_start: self.activation_start,
            operator,
        })
    }
}

fn imported_operator_metadata(candidate: &UserSymbolCandidate) -> Option<ActiveOperatorMetadata> {
    Some(ActiveOperatorMetadata {
        spelling: candidate.spelling.clone(),
        source_module: candidate.source_module.clone(),
        declared_at: SourceSpan::new(0, 0),
        activation_start: 0,
        operator: candidate.operator?,
    })
}

fn operator_arity(fixity: ExportedOperatorFixity) -> UserSymbolArity {
    match fixity {
        ExportedOperatorFixity::Prefix | ExportedOperatorFixity::Postfix => {
            UserSymbolArity::exact(1)
        }
        ExportedOperatorFixity::Infix(_) => UserSymbolArity::exact(2),
    }
}

impl UserSymbolIndex {
    pub fn visible_symbol(&self, spelling: &str) -> Option<&UserSymbolCandidate> {
        self.symbols_by_spelling
            .get(spelling)
            .and_then(|candidates| candidates.last())
    }

    pub fn visible_candidates(&self, spelling: &str) -> Vec<UserSymbolCandidate> {
        self.symbols_by_spelling
            .get(spelling)
            .map(|candidates| visible_user_symbol_candidates(candidates))
            .unwrap_or_default()
    }

    pub fn visible_symbols(&self) -> Vec<&UserSymbolCandidate> {
        let mut symbols = self
            .symbols_by_spelling
            .values()
            .flat_map(|candidates| {
                let visible_import = candidates.last().map(|candidate| candidate.import_ordinal);
                candidates.iter().filter(move |candidate| {
                    visible_import.is_some_and(|import| candidate.import_ordinal == import)
                })
            })
            .collect::<Vec<_>>();
        symbols.sort_by(|left, right| {
            left.spelling
                .cmp(&right.spelling)
                .then_with(|| left.symbol_id.cmp(&right.symbol_id))
        });
        symbols
    }

    pub fn longest_at(&self, input: &str, start: usize) -> Vec<UserSymbolCandidate> {
        let Some(rest) = input.get(start..) else {
            return Vec::new();
        };

        let mut node = &self.trie_root;
        let mut longest_candidates = None;
        for byte in rest.as_bytes() {
            let Some(child) = node.children.get(byte) else {
                break;
            };
            node = child;
            if !node.candidates.is_empty() {
                longest_candidates = Some(node.candidates.as_slice());
            }
        }

        longest_candidates
            .map(visible_user_symbol_candidates)
            .unwrap_or_default()
    }

    fn insert(&mut self, candidate: UserSymbolCandidate) -> Result<(), LexicalEnvironmentError> {
        let spelling = candidate.spelling.clone();
        let candidates = self
            .symbols_by_spelling
            .entry(spelling.clone())
            .or_default();
        if let Some(previous) = candidates
            .iter()
            .find(|previous| previous.import_ordinal != candidate.import_ordinal)
        {
            return Err(LexicalEnvironmentError::UserSymbolImportConflict {
                spelling: candidate.spelling,
                earlier_import: previous.imported_module.clone(),
                later_import: candidate.imported_module,
            });
        }

        candidates.push(candidate);
        sort_user_symbol_candidates(candidates);
        self.sync_trie_terminal(&spelling);
        Ok(())
    }

    fn sync_trie_terminal(&mut self, spelling: &str) {
        let mut node = &mut self.trie_root;
        for byte in spelling.bytes() {
            node = node.children.entry(byte).or_default();
        }
        node.candidates = self
            .symbols_by_spelling
            .get(spelling)
            .expect("inserted spelling should be present")
            .clone();
    }
}

fn visible_user_symbol_candidates(
    spelling_candidates: &[UserSymbolCandidate],
) -> Vec<UserSymbolCandidate> {
    let Some(visible_import) = spelling_candidates
        .last()
        .map(|candidate| candidate.import_ordinal)
    else {
        return Vec::new();
    };
    let mut candidates = spelling_candidates
        .iter()
        .filter(|candidate| candidate.import_ordinal == visible_import)
        .cloned()
        .collect::<Vec<_>>();

    candidates.sort_by(|left, right| {
        right
            .import_ordinal
            .cmp(&left.import_ordinal)
            .then_with(|| left.spelling.cmp(&right.spelling))
            .then_with(|| left.symbol_id.cmp(&right.symbol_id))
    });
    candidates
}

fn sort_user_symbol_candidates(candidates: &mut [UserSymbolCandidate]) {
    candidates.sort_by(|left, right| {
        left.import_ordinal
            .cmp(&right.import_ordinal)
            .then_with(|| left.export_rank.cmp(&right.export_rank))
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.arity.cmp(&right.arity))
            .then_with(|| left.source_module.cmp(&right.source_module))
            .then_with(|| left.symbol_id.cmp(&right.symbol_id))
    });
}

fn sort_operator_metadata(metadata: &mut [ActiveOperatorMetadata]) {
    metadata.sort_by(|left, right| {
        right
            .activation_start
            .cmp(&left.activation_start)
            .then_with(|| left.spelling.cmp(&right.spelling))
            .then_with(|| {
                operator_fixity_tag(left.operator.fixity)
                    .cmp(&operator_fixity_tag(right.operator.fixity))
            })
            .then_with(|| {
                operator_associativity_sort_key(left.operator.fixity)
                    .cmp(&operator_associativity_sort_key(right.operator.fixity))
            })
            .then_with(|| left.operator.precedence.cmp(&right.operator.precedence))
            .then_with(|| left.source_module.cmp(&right.source_module))
            .then_with(|| left.declared_at.start.cmp(&right.declared_at.start))
            .then_with(|| left.declared_at.end.cmp(&right.declared_at.end))
    });
}

fn dedup_operator_metadata(metadata: &mut Vec<ActiveOperatorMetadata>) {
    metadata.dedup_by(|left, right| {
        left.spelling == right.spelling
            && left.activation_start == right.activation_start
            && left.operator == right.operator
    });
}

fn operator_associativity_sort_key(fixity: ExportedOperatorFixity) -> u8 {
    match fixity {
        ExportedOperatorFixity::Infix(associativity) => operator_associativity_tag(associativity),
        ExportedOperatorFixity::Prefix | ExportedOperatorFixity::Postfix => 0,
    }
}

fn operator_fixity_tag(fixity: ExportedOperatorFixity) -> u8 {
    match fixity {
        ExportedOperatorFixity::Prefix => 0,
        ExportedOperatorFixity::Infix(_) => 1,
        ExportedOperatorFixity::Postfix => 2,
    }
}

fn operator_associativity_tag(associativity: ExportedOperatorAssociativity) -> u8 {
    match associativity {
        ExportedOperatorAssociativity::Left => 0,
        ExportedOperatorAssociativity::Right => 1,
        ExportedOperatorAssociativity::NonAssociative => 2,
    }
}

#[cfg(test)]
impl UserSymbolIndex {
    pub(crate) fn trie_node_count(&self) -> usize {
        fn count(node: &UserSymbolTrieNode) -> usize {
            1 + node.children.values().map(count).sum::<usize>()
        }

        count(&self.trie_root)
    }

    pub(crate) fn spelling_count(&self) -> usize {
        self.symbols_by_spelling.len()
    }
}

fn index_module_lexical_summaries(
    summaries: &[ModuleLexicalSummary],
) -> Result<BTreeMap<ModuleId, &ModuleLexicalSummary>, LexicalEnvironmentError> {
    let mut summaries_by_module = BTreeMap::new();
    for summary in summaries {
        if let Some(previous) = summaries_by_module.insert(summary.module_id.clone(), summary)
            && previous != summary
        {
            return Err(LexicalEnvironmentError::InconsistentDuplicateSummary {
                module_id: summary.module_id.clone(),
            });
        }
    }
    Ok(summaries_by_module)
}

fn validate_exported_symbol_shape(
    exported: &ExportedSymbolShape,
) -> Result<(), LexicalEnvironmentError> {
    validate_exported_symbol_spelling(exported)?;
    if !exported.arity.is_valid() {
        return Err(LexicalEnvironmentError::InvalidUserSymbolArity {
            spelling: exported.spelling.clone(),
            module_id: exported.source_module.clone(),
            arity: exported.arity,
        });
    }
    if let Some(operator) = exported.operator {
        let expected_arity = match operator.fixity {
            ExportedOperatorFixity::Prefix | ExportedOperatorFixity::Postfix => 1,
            ExportedOperatorFixity::Infix(_) => 2,
        };
        if exported.kind != UserSymbolKind::Functor
            || exported.arity != UserSymbolArity::exact(expected_arity)
        {
            return Err(LexicalEnvironmentError::InvalidOperatorMetadata {
                spelling: exported.spelling.clone(),
                module_id: exported.source_module.clone(),
                kind: exported.kind,
                arity: exported.arity,
                operator,
            });
        }
    }
    Ok(())
}

fn validate_exported_symbol_spelling(
    exported: &ExportedSymbolShape,
) -> Result<(), LexicalEnvironmentError> {
    if matches!(
        exported.kind,
        UserSymbolKind::Selector | UserSymbolKind::Constructor
    ) {
        return Err(LexicalEnvironmentError::UnsupportedLexicalEntryKind {
            spelling: exported.spelling.clone(),
            module_id: exported.source_module.clone(),
            kind: exported.kind,
        });
    }
    if is_reserved_word(&exported.spelling) {
        return Err(LexicalEnvironmentError::ReservedWordCollision {
            spelling: exported.spelling.clone(),
            module_id: exported.source_module.clone(),
        });
    }
    if is_reserved_symbol(&exported.spelling)
        && !(exported.kind == UserSymbolKind::Functor && exported.spelling == ".")
    {
        return Err(LexicalEnvironmentError::ReservedSymbolCollision {
            spelling: exported.spelling.clone(),
            module_id: exported.source_module.clone(),
        });
    }

    match exported.kind {
        UserSymbolKind::Functor | UserSymbolKind::Predicate => {
            if !is_user_symbol_spelling(&exported.spelling) {
                return Err(LexicalEnvironmentError::InvalidUserSymbolSpelling {
                    spelling: exported.spelling.clone(),
                    module_id: exported.source_module.clone(),
                });
            }
        }
        UserSymbolKind::Mode | UserSymbolKind::Attribute | UserSymbolKind::Structure => {
            if !is_constructor_name_spelling(&exported.spelling) {
                return Err(LexicalEnvironmentError::InvalidConstructorNameSpelling {
                    spelling: exported.spelling.clone(),
                    module_id: exported.source_module.clone(),
                    kind: exported.kind,
                });
            }
        }
        UserSymbolKind::Selector | UserSymbolKind::Constructor => {
            unreachable!("selector and constructor kinds are rejected above")
        }
    }
    Ok(())
}

fn is_local_lexical_entry_spelling(kind: UserSymbolKind, spelling: &str) -> bool {
    if is_reserved_word(spelling) {
        return false;
    }
    if is_reserved_symbol(spelling) && !(kind == UserSymbolKind::Functor && spelling == ".") {
        return false;
    }
    match kind {
        UserSymbolKind::Functor | UserSymbolKind::Predicate => is_user_symbol_spelling(spelling),
        UserSymbolKind::Mode | UserSymbolKind::Attribute | UserSymbolKind::Structure => {
            is_constructor_name_spelling(spelling)
        }
        UserSymbolKind::Selector | UserSymbolKind::Constructor => false,
    }
}

struct LocalDeclarationCollector<'a> {
    pieces: Vec<DeclarationPiece<'a>>,
    alias_definition_ranges: Option<Vec<SourceSpan>>,
    current_module: ModuleId,
    next_rank: u32,
    user_symbols: Vec<LocalUserSymbolDeclaration>,
    operator_declarations: Vec<LocalOperatorDeclaration>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DeclarationPiece<'a> {
    text: &'a str,
    span: SourceSpan,
    kind: DeclarationPieceKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeclarationPieceKind {
    Word,
    Numeral,
    StringLiteral,
    Symbol,
}

impl<'a> LocalDeclarationCollector<'a> {
    fn new(raw: &'a RawTokenStream, current_module: ModuleId) -> Self {
        let pieces = declaration_pieces(raw);
        let alias_definition_ranges = pieces
            .iter()
            .any(|piece| matches!(piece.text, "synonym" | "antonym"))
            .then(|| {
                build_scope_skeleton(raw)
                    .blocks
                    .into_iter()
                    .filter(|block| block.kind == LexicalBlockKind::Definition)
                    .map(|block| block.range)
                    .collect()
            });
        Self {
            pieces,
            alias_definition_ranges,
            current_module,
            next_rank: 0,
            user_symbols: Vec::new(),
            operator_declarations: Vec::new(),
        }
    }

    fn collect(mut self) -> LocalLexicalDeclarations {
        for index in 0..self.pieces.len() {
            if self.is_redefinition(index) {
                continue;
            }
            match self.pieces[index].text {
                "pred" => self.collect_pattern_declaration(
                    index,
                    UserSymbolKind::Predicate,
                    PatternTerminator::Word("means"),
                ),
                "func" => self.collect_pattern_declaration(
                    index,
                    UserSymbolKind::Functor,
                    PatternTerminator::Symbol("->"),
                ),
                "mode" => self.collect_mode_declaration(index),
                "attr" => self.collect_attribute_declaration(index),
                "struct" => self.collect_structure_declaration(index),
                "synonym" | "antonym" => self.collect_alias_declaration(index),
                "infix_operator" | "prefix_operator" | "postfix_operator" => {
                    self.collect_operator_declaration(index)
                }
                _ => {}
            }
        }

        LocalLexicalDeclarations {
            user_symbols: self.user_symbols,
            operator_declarations: self.operator_declarations,
        }
    }

    fn is_redefinition(&self, index: usize) -> bool {
        index > 0 && self.pieces[index - 1].text == "redefine"
    }

    fn collect_pattern_declaration(
        &mut self,
        keyword_index: usize,
        kind: UserSymbolKind,
        terminator: PatternTerminator,
    ) {
        let Some(completion) = self.item_completion(keyword_index) else {
            return;
        };
        let Some(colon) = self.find_symbol(keyword_index + 1, completion.piece_index, ":") else {
            return;
        };
        let Some(pattern_end) = self.find_terminator(colon + 1, completion.piece_index, terminator)
        else {
            return;
        };
        let pattern = &self.pieces[colon + 1..pattern_end];
        // Reserved membership is a predicate head, never a dictionary entry.
        // In particular, do not infer a new spelling from one of its loci.
        if pattern.iter().any(|piece| piece.text == "in") {
            return;
        }
        let parameter_names = self.definition_parameter_names_before(keyword_index);
        if let Some(selection) = select_hyphenated_notation_spelling(pattern) {
            let arity = pattern_arity_excluding_range(
                pattern,
                selection.relative_start,
                selection.relative_end,
            );
            let operator = default_functor_operator_metadata(
                kind,
                pattern,
                selection.relative_start,
                selection.relative_end,
                &parameter_names,
            );
            self.push_user_symbol_shape_with_operator(
                selection.spelling,
                selection.span,
                kind,
                arity,
                completion.activation_start,
                operator,
            );
            return;
        }
        if kind == UserSymbolKind::Predicate {
            let mut heads = Vec::new();
            let mut start = 0;
            while start < pattern.len() {
                let mut end = start + 1;
                while end < pattern.len()
                    && pattern[end - 1].span.end == pattern[end].span.start
                    && !is_declaration_delimiter(pattern[end - 1].text)
                    && !is_declaration_delimiter(pattern[end].text)
                    && !is_reserved_word(pattern[end - 1].text)
                    && !is_reserved_word(pattern[end].text)
                {
                    end += 1;
                }
                if end > start + 1
                    && pattern[start..end]
                        .iter()
                        .any(|piece| piece.kind == DeclarationPieceKind::Word)
                    && pattern[start..end]
                        .iter()
                        .any(|piece| piece.kind == DeclarationPieceKind::Symbol)
                    && !pattern[start..end]
                        .iter()
                        .any(|piece| parameter_names.contains(piece.text))
                {
                    heads.push((start, end));
                }
                start = end;
            }
            if let [(start, end)] = heads.as_slice() {
                // A split inactive head still has exactly the ordinary loci on each side.
                let mut right = &pattern[*end..];
                let template = if right.first().is_some_and(|piece| piece.text == "[") {
                    let Some(close) = right.iter().position(|piece| piece.text == "]") else {
                        return;
                    };
                    let template = &right[1..close];
                    if template.is_empty() {
                        return;
                    }
                    right = &right[close + 1..];
                    template
                } else {
                    &[]
                };
                let valid_loci = [&pattern[..*start], template, right]
                    .into_iter()
                    .enumerate()
                    .all(|(index, mut loci)| {
                        if loci.is_empty() {
                            return true;
                        }
                        if index != 1
                            && loci.first().is_some_and(|piece| piece.text == "(")
                            && loci.last().is_some_and(|piece| piece.text == ")")
                        {
                            loci = &loci[1..loci.len() - 1];
                        }
                        loci.len() % 2 == 1
                            && loci.iter().enumerate().all(|(index, piece)| {
                                if index % 2 == 0 {
                                    piece.kind == DeclarationPieceKind::Word
                                        && !is_reserved_word(piece.text)
                                } else {
                                    piece.text == ","
                                }
                            })
                    });
                let spelling = pattern[*start..*end]
                    .iter()
                    .map(|piece| piece.text)
                    .collect::<String>();
                if valid_loci && is_local_lexical_entry_spelling(kind, &spelling) {
                    self.push_user_symbol_shape_with_operator(
                        spelling,
                        SourceSpan::new(pattern[*start].span.start, pattern[*end - 1].span.end),
                        kind,
                        pattern_arity_excluding_range(pattern, *start, *end),
                        completion.activation_start,
                        None,
                    );
                    return;
                }
            }
            if !heads.is_empty() {
                return;
            }
        }
        let symbol_selections = select_symbol_spelling_pieces(pattern);
        if symbol_selections.is_empty() {
            let Some(selection) =
                select_notation_spelling_with_parameters(pattern, &parameter_names)
            else {
                return;
            };
            let arity = pattern_arity(pattern, selection.relative_index);
            let absolute_index = colon + 1 + selection.relative_index;
            let operator = default_functor_operator_metadata(
                kind,
                pattern,
                selection.relative_index,
                selection.relative_index + 1,
                &parameter_names,
            );
            self.push_user_symbol_with_operator(
                absolute_index,
                kind,
                arity,
                completion.activation_start,
                operator,
            );
        } else {
            let arity = pattern_arity_without_symbol_pieces(pattern);
            let single_selection = (symbol_selections.len() == 1).then_some(symbol_selections[0]);
            let selections = symbol_selections
                .into_iter()
                .map(|selection| {
                    let operator = single_selection.and_then(|selection| {
                        default_functor_operator_metadata(
                            kind,
                            pattern,
                            selection.relative_index,
                            selection.relative_index + 1,
                            &parameter_names,
                        )
                    });
                    (selection, operator)
                })
                .collect::<Vec<_>>();
            for (selection, operator) in selections {
                let absolute_index = colon + 1 + selection.relative_index;
                self.push_user_symbol_with_operator(
                    absolute_index,
                    kind,
                    arity,
                    completion.activation_start,
                    operator,
                );
            }
        }
    }

    fn collect_mode_declaration(&mut self, keyword_index: usize) {
        let Some(completion) = self.item_completion(keyword_index) else {
            return;
        };
        let Some(colon) = self.find_symbol(keyword_index + 1, completion.piece_index, ":") else {
            return;
        };
        let name_end = self
            .find_word(colon + 1, completion.piece_index, "is")
            .unwrap_or(completion.piece_index);
        let Some(selection) = select_constructor_spelling(&self.pieces[colon + 1..name_end]) else {
            return;
        };
        self.push_user_symbol_shape(
            selection.spelling,
            selection.span,
            UserSymbolKind::Mode,
            UserSymbolArity::exact(0),
            completion.activation_start,
        );
    }

    fn collect_attribute_declaration(&mut self, keyword_index: usize) {
        let Some(completion) = self.item_completion(keyword_index) else {
            return;
        };
        let Some(colon) = self.find_symbol(keyword_index + 1, completion.piece_index, ":") else {
            return;
        };
        let Some(is_index) = self.find_word(colon + 1, completion.piece_index, "is") else {
            return;
        };
        let name_end = self
            .find_word(is_index + 1, completion.piece_index, "means")
            .unwrap_or(completion.piece_index);
        let parameter_names = self.definition_parameter_names_before(keyword_index);
        let Some(selection) = select_attribute_constructor_spelling(
            &self.pieces[is_index + 1..name_end],
            &parameter_names,
        ) else {
            return;
        };
        self.push_user_symbol_shape(
            selection.spelling,
            selection.span,
            UserSymbolKind::Attribute,
            UserSymbolArity::exact(1),
            completion.activation_start,
        );
    }

    fn collect_structure_declaration(&mut self, keyword_index: usize) {
        let Some(completion) = self.struct_completion(keyword_index) else {
            return;
        };
        let name_end = self
            .find_word(keyword_index + 1, completion.piece_index, "where")
            .unwrap_or(completion.piece_index);
        let Some(selection) =
            select_constructor_spelling(&self.pieces[keyword_index + 1..name_end])
        else {
            return;
        };
        self.push_user_symbol_shape(
            selection.spelling,
            selection.span,
            UserSymbolKind::Structure,
            UserSymbolArity::exact(0),
            completion.activation_start,
        );
    }

    fn collect_alias_declaration(&mut self, keyword_index: usize) {
        let Some(completion) = self.item_completion(keyword_index) else {
            return;
        };
        let Some(for_index) = self.find_word(keyword_index + 1, completion.piece_index, "for")
        else {
            return;
        };
        let pattern = self.pieces[keyword_index + 1..for_index].to_vec();
        if pattern.iter().any(|piece| piece.text == "in") {
            return;
        }
        let original = self.pieces[for_index + 1..completion.piece_index].to_vec();
        let mut parameter_names = self.definition_parameter_names_before(keyword_index);
        let mut kinds = if original.iter().any(|piece| piece.text == "in") {
            // The reference names the loci even outside a definition block.
            for (index, piece) in original.iter().enumerate() {
                if piece.kind == DeclarationPieceKind::Word
                    && piece.text != "in"
                    && !original.get(index + 1).is_some_and(|next| next.text == ".")
                {
                    parameter_names.insert(piece.text.to_owned());
                }
            }
            BTreeSet::from([UserSymbolKind::Predicate])
        } else {
            self.matching_alias_kinds(&original, &parameter_names, keyword_index)
        };
        if kinds.is_empty() {
            let fallback_kind = if pattern_has_operator_like_notation(&pattern)
                || pattern_has_operator_like_notation(&original)
            {
                UserSymbolKind::Functor
            } else {
                UserSymbolKind::Mode
            };
            kinds.insert(fallback_kind);
        }

        if kinds.len() == 1 && kinds.contains(&UserSymbolKind::Mode) {
            let Some(selection) =
                select_constructor_spelling_with_parameters(&pattern, &parameter_names)
            else {
                return;
            };
            self.push_user_symbol_shape(
                selection.spelling,
                selection.span,
                UserSymbolKind::Mode,
                UserSymbolArity::exact(0),
                completion.activation_start,
            );
            return;
        }

        let selections = select_alias_notation_spelling(&pattern, &parameter_names);
        if selections.is_empty() {
            return;
        }
        let has_single_spelling = selections.len() == 1;
        let mut published = BTreeSet::new();
        for selection in selections {
            let arity = pattern_arity_excluding_range(
                &pattern,
                selection.relative_start,
                selection.relative_end,
            );
            let operator = has_single_spelling
                .then(|| {
                    default_functor_operator_metadata(
                        UserSymbolKind::Functor,
                        &pattern,
                        selection.relative_start,
                        selection.relative_end,
                        &parameter_names,
                    )
                })
                .flatten();
            for kind in &kinds {
                if !published.insert((selection.spelling.clone(), *kind)) {
                    continue;
                }
                self.push_user_symbol_shape_with_operator(
                    selection.spelling.clone(),
                    selection.span,
                    *kind,
                    arity,
                    completion.activation_start,
                    (kind == &UserSymbolKind::Functor)
                        .then_some(operator)
                        .flatten(),
                );
            }
        }
    }

    fn matching_alias_kinds(
        &self,
        original: &[DeclarationPiece<'_>],
        parameter_names: &BTreeSet<String>,
        keyword_index: usize,
    ) -> BTreeSet<UserSymbolKind> {
        let position = self.pieces[keyword_index].span.start;
        let mut kinds = BTreeSet::new();
        for selection in select_alias_notation_spelling(original, parameter_names) {
            let arity = pattern_arity_excluding_range(
                original,
                selection.relative_start,
                selection.relative_end,
            );
            for declaration in &self.user_symbols {
                if declaration.activation_start <= position
                    && declaration.spelling == selection.spelling
                    && declaration.arity == arity
                    && matches!(
                        declaration.kind,
                        UserSymbolKind::Functor | UserSymbolKind::Predicate
                    )
                {
                    kinds.insert(declaration.kind);
                }
            }
        }
        kinds
    }

    fn collect_operator_declaration(&mut self, keyword_index: usize) {
        let Some(completion) = self.item_completion(keyword_index) else {
            return;
        };
        let operator_spelling = self.pieces[keyword_index + 1..completion.piece_index]
            .iter()
            .find(|piece| piece.kind == DeclarationPieceKind::StringLiteral)
            .and_then(|piece| unquote_string_literal(piece.text).map(|spelling| (piece, spelling)));
        let Some((piece, spelling)) = operator_spelling else {
            return;
        };
        let operator = self.operator_metadata(keyword_index, completion.piece_index);
        self.operator_declarations.push(LocalOperatorDeclaration {
            spelling,
            source_module: self.current_module.clone(),
            declared_at: piece.span,
            activation_start: completion.activation_start,
            operator,
        });
    }

    fn operator_metadata(
        &self,
        keyword_index: usize,
        item_end: usize,
    ) -> Option<ExportedOperatorMetadata> {
        let keyword = self.pieces[keyword_index].text;
        let precedence = self.pieces[keyword_index + 1..item_end]
            .iter()
            .rev()
            .find(|piece| piece.kind == DeclarationPieceKind::Numeral)
            .and_then(|piece| piece.text.parse::<u8>().ok())?;
        let fixity = match keyword {
            "prefix_operator" => ExportedOperatorFixity::Prefix,
            "postfix_operator" => ExportedOperatorFixity::Postfix,
            "infix_operator" => {
                let associativity = self.pieces[keyword_index + 1..item_end].iter().find_map(
                    |piece| match piece.text {
                        "left" => Some(ExportedOperatorAssociativity::Left),
                        "right" => Some(ExportedOperatorAssociativity::Right),
                        "none" => Some(ExportedOperatorAssociativity::NonAssociative),
                        _ => None,
                    },
                )?;
                ExportedOperatorFixity::Infix(associativity)
            }
            _ => return None,
        };
        Some(ExportedOperatorMetadata { fixity, precedence })
    }

    fn push_user_symbol_with_operator(
        &mut self,
        piece_index: usize,
        kind: UserSymbolKind,
        arity: UserSymbolArity,
        activation_start: SourcePos,
        operator: Option<ExportedOperatorMetadata>,
    ) {
        let piece = &self.pieces[piece_index];
        self.push_user_symbol_shape_with_operator(
            piece.text.to_owned(),
            piece.span,
            kind,
            arity,
            activation_start,
            operator,
        );
    }

    fn push_user_symbol_shape(
        &mut self,
        spelling: String,
        span: SourceSpan,
        kind: UserSymbolKind,
        arity: UserSymbolArity,
        activation_start: SourcePos,
    ) {
        self.push_user_symbol_shape_with_operator(
            spelling,
            span,
            kind,
            arity,
            activation_start,
            None,
        );
    }

    fn push_user_symbol_shape_with_operator(
        &mut self,
        spelling: String,
        span: SourceSpan,
        kind: UserSymbolKind,
        arity: UserSymbolArity,
        activation_start: SourcePos,
        operator: Option<ExportedOperatorMetadata>,
    ) {
        if !is_local_lexical_entry_spelling(kind, &spelling) || !arity.is_valid() {
            return;
        }

        let operator = operator.filter(|_| {
            !self.user_symbols.iter().any(|declaration| {
                declaration.spelling == spelling && declaration.operator.is_some()
            })
        });

        let rank = ExportRank(self.next_rank);
        self.next_rank += 1;
        self.user_symbols.push(LocalUserSymbolDeclaration {
            spelling: spelling.clone(),
            symbol_id: SymbolId::new(format!(
                "{}#local:{}:{}",
                self.current_module.as_str(),
                rank.get(),
                spelling
            )),
            source_module: self.current_module.clone(),
            export_rank: rank,
            kind,
            arity,
            operator,
            declared_at: span,
            activation_start,
        });
    }

    fn definition_parameter_names_before(&self, keyword_index: usize) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        let block_start = if let Some(definition_ranges) = &self.alias_definition_ranges {
            let position = self.pieces[keyword_index].span.start;
            let Some(definition_start) = definition_ranges
                .iter()
                .filter(|range| range.start <= position && position < range.end)
                .map(|range| range.start)
                .max()
            else {
                return names;
            };
            self.pieces
                .iter()
                .position(|piece| piece.span.start >= definition_start)
                .map_or(0, |index| index + 1)
        } else {
            self.pieces
                .get(..keyword_index)
                .and_then(|pieces| pieces.iter().rposition(|piece| piece.text == "definition"))
                .map_or(0, |index| index + 1)
        };

        let mut cursor = block_start;
        while cursor < keyword_index {
            if self.pieces[cursor].text != "let" {
                cursor += 1;
                continue;
            }
            let Some(end) = self.find_symbol(cursor + 1, keyword_index, ";") else {
                break;
            };
            collect_let_parameter_names(&self.pieces[cursor + 1..end], &mut names);
            cursor = end + 1;
        }
        names
    }

    fn item_completion(&self, keyword_index: usize) -> Option<ItemCompletion> {
        if self.pieces[keyword_index].text == "struct" {
            return self.struct_completion(keyword_index);
        }
        let semicolon = self.find_symbol(keyword_index + 1, self.pieces.len(), ";")?;
        let completion = ItemCompletion {
            piece_index: semicolon,
            activation_start: self.pieces[semicolon].span.end,
        };
        Some(self.extend_completion_through_declaration_trail(completion))
    }

    fn struct_completion(&self, keyword_index: usize) -> Option<ItemCompletion> {
        let mut cursor = keyword_index + 1;
        while cursor < self.pieces.len() {
            if self.pieces[cursor].text == "end"
                && self
                    .pieces
                    .get(cursor + 1)
                    .is_some_and(|piece| piece.text == ";")
            {
                return Some(ItemCompletion {
                    piece_index: cursor + 1,
                    activation_start: self.pieces[cursor + 1].span.end,
                });
            }
            cursor += 1;
        }
        self.item_completion_fallback(keyword_index)
    }

    fn extend_completion_through_declaration_trail(
        &self,
        mut completion: ItemCompletion,
    ) -> ItemCompletion {
        while self
            .pieces
            .get(completion.piece_index + 1)
            .is_some_and(|piece| is_declaration_trailing_keyword(piece.text))
        {
            let trail_start = completion.piece_index + 1;
            let next_semicolon = if self
                .find_word(trail_start, self.pieces.len(), "proof")
                .is_some_and(|proof| {
                    self.find_symbol(trail_start, self.pieces.len(), ";")
                        .is_some_and(|semicolon| proof < semicolon)
                }) {
                self.find_end_semicolon(trail_start)
            } else {
                self.find_symbol(trail_start, self.pieces.len(), ";")
            };

            let Some(semicolon) = next_semicolon else {
                break;
            };
            completion = ItemCompletion {
                piece_index: semicolon,
                activation_start: self.pieces[semicolon].span.end,
            };
        }
        completion
    }

    fn item_completion_fallback(&self, keyword_index: usize) -> Option<ItemCompletion> {
        let semicolon = self.find_symbol(keyword_index + 1, self.pieces.len(), ";")?;
        Some(ItemCompletion {
            piece_index: semicolon,
            activation_start: self.pieces[semicolon].span.end,
        })
    }

    fn find_symbol(&self, start: usize, end: usize, symbol: &str) -> Option<usize> {
        self.pieces[start..end]
            .iter()
            .position(|piece| piece.kind == DeclarationPieceKind::Symbol && piece.text == symbol)
            .map(|index| start + index)
    }

    fn find_word(&self, start: usize, end: usize, word: &str) -> Option<usize> {
        self.pieces[start..end]
            .iter()
            .position(|piece| piece.kind == DeclarationPieceKind::Word && piece.text == word)
            .map(|index| start + index)
    }

    fn find_terminator(
        &self,
        start: usize,
        end: usize,
        terminator: PatternTerminator,
    ) -> Option<usize> {
        self.pieces[start..end]
            .iter()
            .position(|piece| match terminator {
                PatternTerminator::Word(word) => {
                    piece.kind == DeclarationPieceKind::Word && piece.text == word
                }
                PatternTerminator::Symbol(symbol) => {
                    piece.kind == DeclarationPieceKind::Symbol && piece.text == symbol
                }
            })
            .map(|index| start + index)
    }

    fn find_end_semicolon(&self, start: usize) -> Option<usize> {
        let mut depth = 0usize;
        for cursor in start..self.pieces.len() {
            let piece = &self.pieces[cursor];
            if piece.kind != DeclarationPieceKind::Word {
                continue;
            }
            if is_trailing_proof_block_opener(piece.text) {
                depth += 1;
                continue;
            }
            if piece.text == "end" && depth > 0 {
                depth -= 1;
                if depth == 0
                    && self.pieces.get(cursor + 1).is_some_and(|next| {
                        next.kind == DeclarationPieceKind::Symbol && next.text == ";"
                    })
                {
                    return Some(cursor + 1);
                }
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ItemCompletion {
    piece_index: usize,
    activation_start: SourcePos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PatternTerminator {
    Word(&'static str),
    Symbol(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SpellingSelection {
    relative_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ConstructorSelection {
    spelling: String,
    span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MultiPieceSelection {
    relative_start: usize,
    relative_end: usize,
    spelling: String,
    span: SourceSpan,
}

fn select_notation_spelling_with_parameters(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> Option<SpellingSelection> {
    if let Some(selection) = select_parenthesized_notation_spelling(pieces, parameter_names) {
        return Some(selection);
    }

    pieces
        .iter()
        .position(|piece| {
            piece.kind == DeclarationPieceKind::Symbol && !is_declaration_delimiter(piece.text)
        })
        .or_else(|| select_word_notation_spelling(pieces, parameter_names))
        .map(|relative_index| SpellingSelection { relative_index })
}

fn select_parenthesized_notation_spelling(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> Option<SpellingSelection> {
    (pieces.first().is_some_and(|piece| {
        piece.kind == DeclarationPieceKind::Word && !parameter_names.contains(piece.text)
    }) && pieces
        .get(1)
        .is_some_and(|piece| piece.kind == DeclarationPieceKind::Symbol && piece.text == "("))
    .then_some(SpellingSelection { relative_index: 0 })
}

fn select_word_notation_spelling(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> Option<usize> {
    let word_indexes = pieces
        .iter()
        .enumerate()
        .filter(|(_, piece)| {
            piece.kind == DeclarationPieceKind::Word
                && !is_reserved_word(piece.text)
                && !parameter_names.contains(piece.text)
        })
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    match word_indexes.as_slice() {
        [] => None,
        [only] => Some(*only),
        [first, second] => {
            second_word_is_likely_infix_notation(&pieces[*first], &pieces[*second], false)
                .then_some(*second)
                .or(Some(*first))
        }
        [first, second, rest @ ..] => second_word_is_likely_infix_notation(
            &pieces[*first],
            &pieces[*second],
            !rest.is_empty(),
        )
        .then_some(*second)
        .or(Some(*first)),
    }
}

fn select_alias_notation_spelling(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> Vec<MultiPieceSelection> {
    if let Some(selection) =
        select_hyphenated_notation_spelling_with_parameters(pieces, parameter_names)
    {
        return vec![selection];
    }

    let symbol_selections = select_symbol_spelling_pieces(pieces)
        .into_iter()
        .filter(|selection| !is_constructor_hyphen_at(pieces, selection.relative_index))
        .collect::<Vec<_>>();
    if !symbol_selections.is_empty() {
        return symbol_selections
            .into_iter()
            .map(|selection| {
                let piece = &pieces[selection.relative_index];
                MultiPieceSelection {
                    relative_start: selection.relative_index,
                    relative_end: selection.relative_index + 1,
                    spelling: piece.text.to_owned(),
                    span: piece.span,
                }
            })
            .collect();
    }

    let selection = select_parenthesized_notation_spelling(pieces, parameter_names).or_else(|| {
        select_word_notation_spelling(pieces, parameter_names)
            .map(|relative_index| SpellingSelection { relative_index })
    });
    let Some(selection) = selection else {
        return Vec::new();
    };
    let piece = &pieces[selection.relative_index];
    Some(MultiPieceSelection {
        relative_start: selection.relative_index,
        relative_end: selection.relative_index + 1,
        spelling: piece.text.to_owned(),
        span: piece.span,
    })
    .into_iter()
    .collect()
}

fn default_functor_operator_metadata(
    kind: UserSymbolKind,
    pieces: &[DeclarationPiece<'_>],
    spelling_start: usize,
    spelling_end: usize,
    parameter_names: &BTreeSet<String>,
) -> Option<ExportedOperatorMetadata> {
    if kind != UserSymbolKind::Functor {
        return None;
    }

    let mut depth = 0usize;
    let mut left_operands = 0usize;
    let mut right_operands = 0usize;
    for (index, piece) in pieces.iter().enumerate() {
        match piece.text {
            "(" | "[" | "{" => {
                depth += 1;
                continue;
            }
            ")" | "]" | "}" => {
                depth = depth.saturating_sub(1);
                continue;
            }
            _ => {}
        }
        if depth != 0
            || piece.kind != DeclarationPieceKind::Word
            || (!parameter_names.contains(piece.text) && !is_likely_locus_word(piece.text))
        {
            continue;
        }
        if index < spelling_start {
            left_operands += 1;
        } else if index >= spelling_end {
            right_operands += 1;
        }
    }

    let fixity = match (left_operands, right_operands) {
        (0, 1) => ExportedOperatorFixity::Prefix,
        (1, 0) => ExportedOperatorFixity::Postfix,
        (1, 1) => ExportedOperatorFixity::Infix(ExportedOperatorAssociativity::NonAssociative),
        _ => return None,
    };
    Some(ExportedOperatorMetadata {
        fixity,
        precedence: 64,
    })
}

fn select_symbol_spelling_pieces(pieces: &[DeclarationPiece<'_>]) -> Vec<SpellingSelection> {
    pieces
        .iter()
        .enumerate()
        .filter(|(_, piece)| {
            piece.kind == DeclarationPieceKind::Symbol && !is_declaration_delimiter(piece.text)
        })
        .map(|(relative_index, _)| SpellingSelection { relative_index })
        .collect()
}

fn select_hyphenated_notation_spelling(
    pieces: &[DeclarationPiece<'_>],
) -> Option<MultiPieceSelection> {
    select_hyphenated_notation_spelling_with_parameters(pieces, &BTreeSet::new())
}

fn select_hyphenated_notation_spelling_with_parameters(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> Option<MultiPieceSelection> {
    for index in 1..pieces.len().saturating_sub(1) {
        let hyphen = &pieces[index];
        if hyphen.kind != DeclarationPieceKind::Symbol || hyphen.text != "-" {
            continue;
        }
        if !is_constructor_segment_piece(&pieces[index - 1])
            || !is_constructor_segment_piece(&pieces[index + 1])
            || pieces[index - 1].span.end != hyphen.span.start
            || pieces[index + 1].span.start != hyphen.span.end
        {
            continue;
        }
        if is_likely_locus_word(pieces[index - 1].text)
            && is_likely_locus_word(pieces[index + 1].text)
        {
            continue;
        }

        let mut start = index - 1;
        while start >= 2
            && pieces[start - 1].kind == DeclarationPieceKind::Symbol
            && pieces[start - 1].text == "-"
            && pieces[start - 2].span.end == pieces[start - 1].span.start
            && pieces[start].span.start == pieces[start - 1].span.end
            && is_constructor_segment_piece(&pieces[start - 2])
        {
            start -= 2;
        }

        let mut end = index + 2;
        while end + 1 < pieces.len()
            && pieces[end].kind == DeclarationPieceKind::Symbol
            && pieces[end].text == "-"
            && pieces[end - 1].span.end == pieces[end].span.start
            && pieces[end + 1].span.start == pieces[end].span.end
            && is_constructor_segment_piece(&pieces[end + 1])
        {
            end += 2;
        }

        if pieces[start..end].iter().any(|piece| {
            piece.kind == DeclarationPieceKind::Word && parameter_names.contains(piece.text)
        }) {
            continue;
        }

        let span = SourceSpan::new(pieces[start].span.start, pieces[end - 1].span.end);
        let mut spelling = String::new();
        for piece in &pieces[start..end] {
            spelling.push_str(piece.text);
        }
        if is_user_symbol_spelling(&spelling) {
            return Some(MultiPieceSelection {
                relative_start: start,
                relative_end: end,
                spelling,
                span,
            });
        }
    }
    None
}

fn pattern_has_operator_like_notation(pieces: &[DeclarationPiece<'_>]) -> bool {
    pieces.iter().enumerate().any(|(index, piece)| {
        matches!(
            piece.kind,
            DeclarationPieceKind::Symbol | DeclarationPieceKind::StringLiteral
        ) && !is_declaration_delimiter(piece.text)
            && !is_constructor_hyphen_at(pieces, index)
    })
}

fn is_constructor_hyphen_at(pieces: &[DeclarationPiece<'_>], index: usize) -> bool {
    let Some(piece) = pieces.get(index) else {
        return false;
    };
    piece.kind == DeclarationPieceKind::Symbol
        && piece.text == "-"
        && pieces
            .get(index.wrapping_sub(1))
            .is_some_and(is_constructor_segment_piece)
        && pieces
            .get(index + 1)
            .is_some_and(is_constructor_segment_piece)
        && pieces[index - 1].span.end == piece.span.start
        && pieces[index + 1].span.start == piece.span.end
}

fn is_likely_locus_word(value: &str) -> bool {
    value.len() == 1
        && value
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_lowercase() || ch == '_')
}

fn second_word_is_likely_infix_notation(
    first: &DeclarationPiece<'_>,
    second: &DeclarationPiece<'_>,
    has_right_locus: bool,
) -> bool {
    let first_text = first.text;
    let second_text = second.text;
    first_text.len() == 1
        && first_text
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_lowercase() || ch == '_')
        && (has_right_locus
            || second_text.len() > 1
            || second_text.contains('_')
            || second_text.contains('\'')
            || second_text
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_uppercase()))
}

fn select_constructor_spelling(pieces: &[DeclarationPiece<'_>]) -> Option<ConstructorSelection> {
    let mut index = 0;
    while index < pieces.len() {
        let piece = &pieces[index];
        if is_constructor_boundary_word(piece.text) || piece.kind == DeclarationPieceKind::Symbol {
            index += 1;
            continue;
        }
        if let Some(selection) = readable_constructor_spelling_at(pieces, index) {
            return Some(selection);
        }
        if piece.kind == DeclarationPieceKind::Word && is_constructor_name_spelling(piece.text) {
            return Some(ConstructorSelection {
                spelling: piece.text.to_owned(),
                span: piece.span,
            });
        }
        index += 1;
    }
    None
}

fn select_constructor_spelling_with_parameters(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> Option<ConstructorSelection> {
    let mut index = 0;
    while index < pieces.len() {
        let piece = &pieces[index];
        if is_constructor_boundary_word(piece.text) || piece.kind == DeclarationPieceKind::Symbol {
            index += 1;
            continue;
        }
        if let Some(selection) = readable_constructor_spelling_at(pieces, index) {
            let contains_parameter = pieces.iter().any(|candidate| {
                candidate.span.start >= selection.span.start
                    && candidate.span.end <= selection.span.end
                    && candidate.kind == DeclarationPieceKind::Word
                    && parameter_names.contains(candidate.text)
            });
            if !contains_parameter {
                return Some(selection);
            }
        }
        if piece.kind == DeclarationPieceKind::Word
            && !parameter_names.contains(piece.text)
            && is_constructor_name_spelling(piece.text)
        {
            return Some(ConstructorSelection {
                spelling: piece.text.to_owned(),
                span: piece.span,
            });
        }
        index += 1;
    }
    None
}

fn select_attribute_constructor_spelling(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> Option<ConstructorSelection> {
    select_attribute_name_after_param_prefix(pieces, parameter_names)
        .or_else(|| select_constructor_spelling(pieces))
}

fn select_attribute_name_after_param_prefix(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> Option<ConstructorSelection> {
    match pieces.first()? {
        first
            if is_attribute_param_piece(first, parameter_names)
                && pieces.get(1).is_some_and(|piece| {
                    piece.kind == DeclarationPieceKind::Symbol
                        && piece.text == "-"
                        && first.span.end == piece.span.start
                }) =>
        {
            let hyphen = &pieces[1];
            let name = select_constructor_spelling_at(pieces, 2)?;
            (pieces[name.relative_start].span.start == hyphen.span.end).then_some(name.selection)
        }
        first if first.kind == DeclarationPieceKind::Symbol && first.text == "(" => {
            let close_index = pieces.iter().position(|piece| {
                piece.kind == DeclarationPieceKind::Symbol && piece.text == ")"
            })?;
            let hyphen = pieces.get(close_index + 1)?;
            if hyphen.kind != DeclarationPieceKind::Symbol
                || hyphen.text != "-"
                || pieces[close_index].span.end != hyphen.span.start
                || !is_attribute_param_list(&pieces[1..close_index], parameter_names)
            {
                return None;
            }
            let name = select_constructor_spelling_at(pieces, close_index + 2)?;
            (pieces[name.relative_start].span.start == hyphen.span.end).then_some(name.selection)
        }
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RelativeConstructorSelection {
    relative_start: usize,
    selection: ConstructorSelection,
}

fn select_constructor_spelling_at(
    pieces: &[DeclarationPiece<'_>],
    index: usize,
) -> Option<RelativeConstructorSelection> {
    let piece = pieces.get(index)?;
    if let Some(selection) = readable_constructor_spelling_at(pieces, index) {
        return Some(RelativeConstructorSelection {
            relative_start: index,
            selection,
        });
    }
    if piece.kind == DeclarationPieceKind::Word && is_constructor_name_spelling(piece.text) {
        return Some(RelativeConstructorSelection {
            relative_start: index,
            selection: ConstructorSelection {
                spelling: piece.text.to_owned(),
                span: piece.span,
            },
        });
    }
    None
}

fn readable_constructor_spelling_at(
    pieces: &[DeclarationPiece<'_>],
    start: usize,
) -> Option<ConstructorSelection> {
    let first = pieces.get(start)?;
    if !is_constructor_segment_piece(first) {
        return None;
    }

    let mut cursor = start;
    let mut spelling = first.text.to_owned();
    let mut span = first.span;
    let mut saw_hyphen = false;
    while let (Some(hyphen), Some(next)) = (pieces.get(cursor + 1), pieces.get(cursor + 2)) {
        if hyphen.text != "-"
            || hyphen.kind != DeclarationPieceKind::Symbol
            || hyphen.span.start != span.end
            || !is_constructor_segment_piece(next)
            || next.span.start != hyphen.span.end
        {
            break;
        }
        spelling.push('-');
        spelling.push_str(next.text);
        span = SourceSpan::new(span.start, next.span.end);
        cursor += 2;
        saw_hyphen = true;
    }

    (saw_hyphen && is_constructor_name_spelling(&spelling))
        .then_some(ConstructorSelection { spelling, span })
}

fn is_constructor_segment_piece(piece: &DeclarationPiece<'_>) -> bool {
    matches!(
        piece.kind,
        DeclarationPieceKind::Word | DeclarationPieceKind::Numeral
    ) && piece
        .text
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '\'')
}

fn is_constructor_boundary_word(value: &str) -> bool {
    matches!(value, "of" | "over" | "where" | "is" | "means")
}

fn is_attribute_param_piece(
    piece: &DeclarationPiece<'_>,
    parameter_names: &BTreeSet<String>,
) -> bool {
    match piece.kind {
        DeclarationPieceKind::Numeral => true,
        DeclarationPieceKind::Word => parameter_names.contains(piece.text),
        DeclarationPieceKind::StringLiteral | DeclarationPieceKind::Symbol => false,
    }
}

fn is_attribute_param_list(
    pieces: &[DeclarationPiece<'_>],
    parameter_names: &BTreeSet<String>,
) -> bool {
    if pieces.is_empty() {
        return false;
    }
    let mut expect_param = true;
    for piece in pieces {
        if expect_param {
            if !is_attribute_param_piece(piece, parameter_names) {
                return false;
            }
            expect_param = false;
        } else {
            if piece.kind != DeclarationPieceKind::Symbol || piece.text != "," {
                return false;
            }
            expect_param = true;
        }
    }
    !expect_param
}

fn collect_let_parameter_names(pieces: &[DeclarationPiece<'_>], names: &mut BTreeSet<String>) {
    let mut pending_names = Vec::new();
    let mut scanning_type = false;
    let mut type_has_parameter_separator = false;
    let mut depth = 0usize;
    for (index, piece) in pieces.iter().enumerate() {
        match piece.text {
            "(" | "[" | "{" => {
                if scanning_type {
                    depth += 1;
                }
                continue;
            }
            ")" | "]" | "}" => {
                if scanning_type {
                    depth = depth.saturating_sub(1);
                }
                continue;
            }
            _ => {}
        }
        if depth == 0 && matches!(piece.text, "such" | "by") {
            break;
        }
        if depth == 0 && matches!(piece.text, "be" | "being") {
            names.extend(pending_names.drain(..));
            scanning_type = true;
            type_has_parameter_separator = false;
            continue;
        }
        if depth == 0 && scanning_type && matches!(piece.text, "of" | "over") {
            type_has_parameter_separator = true;
            continue;
        }
        if depth == 0 && piece.kind == DeclarationPieceKind::Symbol && piece.text == "," {
            if scanning_type {
                let starts_explicit_segment = !type_has_parameter_separator
                    || likely_explicit_let_segment_starts_at(&pieces[index + 1..], true);
                if starts_explicit_segment {
                    pending_names.clear();
                    scanning_type = false;
                }
            }
            continue;
        }
        if !scanning_type && piece.kind == DeclarationPieceKind::Word && is_identifier(piece.text) {
            pending_names.push(piece.text.to_owned());
        }
    }
    names.extend(pending_names);
}

fn likely_explicit_let_segment_starts_at(
    pieces: &[DeclarationPiece<'_>],
    allow_comma_separated_names: bool,
) -> bool {
    let mut expect_name = true;
    let mut name_count = 0usize;
    let mut first_name_is_lowerish = false;
    let mut all_names_are_likely_values = true;
    for piece in pieces {
        if matches!(piece.text, "be" | "being") {
            return all_names_are_likely_values
                && match name_count {
                    0 => false,
                    1 => true,
                    _ => first_name_is_lowerish,
                };
        }
        if expect_name {
            if piece.kind == DeclarationPieceKind::Word && is_identifier(piece.text) {
                if name_count == 0 {
                    first_name_is_lowerish = is_lowerish_value_binding_name(piece.text);
                }
                name_count += 1;
                all_names_are_likely_values &= is_likely_value_binding_name(piece.text);
                expect_name = false;
                continue;
            }
            return false;
        }
        if piece.kind == DeclarationPieceKind::Symbol && piece.text == "," {
            if !allow_comma_separated_names {
                return false;
            }
            expect_name = true;
            continue;
        }
        return false;
    }
    false
}

fn is_likely_value_binding_name(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        || first == '_'
        || (first.is_ascii_uppercase() && chars.next().is_none())
}

fn is_lowerish_value_binding_name(value: &str) -> bool {
    value
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_lowercase() || ch == '_')
}

fn pattern_arity(pieces: &[DeclarationPiece<'_>], spelling_index: usize) -> UserSymbolArity {
    let arity = pieces
        .iter()
        .enumerate()
        .filter(|(index, piece)| {
            *index != spelling_index
                && piece.kind == DeclarationPieceKind::Word
                && !is_reserved_word(piece.text)
                && !is_inside_template_loci(pieces, *index)
        })
        .count();
    UserSymbolArity::exact(arity.min(u16::MAX as usize) as u16)
}

fn pattern_arity_excluding_range(
    pieces: &[DeclarationPiece<'_>],
    spelling_start: usize,
    spelling_end: usize,
) -> UserSymbolArity {
    let arity = pieces
        .iter()
        .enumerate()
        .filter(|(index, piece)| {
            (*index < spelling_start || *index >= spelling_end)
                && piece.kind == DeclarationPieceKind::Word
                && !is_reserved_word(piece.text)
                && !is_inside_template_loci(pieces, *index)
        })
        .count();
    UserSymbolArity::exact(arity.min(u16::MAX as usize) as u16)
}

fn pattern_arity_without_symbol_pieces(pieces: &[DeclarationPiece<'_>]) -> UserSymbolArity {
    let arity = pieces
        .iter()
        .enumerate()
        .filter(|(index, piece)| {
            piece.kind == DeclarationPieceKind::Word
                && !is_reserved_word(piece.text)
                && !is_inside_template_loci(pieces, *index)
        })
        .count();
    UserSymbolArity::exact(arity.min(u16::MAX as usize) as u16)
}

fn is_inside_template_loci(pieces: &[DeclarationPiece<'_>], index: usize) -> bool {
    let mut depth = 0usize;
    for piece in &pieces[..index] {
        match piece.text {
            "[" => depth += 1,
            "]" => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    depth > 0
}

fn declaration_pieces(raw: &RawTokenStream) -> Vec<DeclarationPiece<'_>> {
    let mut pieces = Vec::new();
    for token in &raw.tokens {
        match token.kind {
            RawTokenKind::Layout | RawTokenKind::Error => {}
            RawTokenKind::AnnotationMarker => pieces.push(DeclarationPiece {
                text: &token.lexeme,
                span: token.span,
                kind: DeclarationPieceKind::Symbol,
            }),
            RawTokenKind::LexemeRun | RawTokenKind::NumeralLike => {
                split_declaration_run(&token.lexeme, token.span.start, &mut pieces);
            }
        }
    }
    pieces
}

fn split_declaration_run<'a>(
    run: &'a str,
    base: SourcePos,
    pieces: &mut Vec<DeclarationPiece<'a>>,
) {
    let mut cursor = 0;
    while cursor < run.len() {
        let rest = &run[cursor..];
        if let Some((_, len)) = structural_symbol_prefix(rest) {
            pieces.push(DeclarationPiece {
                text: &rest[..len],
                span: SourceSpan::new(base + cursor, base + cursor + len),
                kind: DeclarationPieceKind::Symbol,
            });
            cursor += len;
            continue;
        }
        if let Some(len) = string_literal_piece_len(rest) {
            pieces.push(DeclarationPiece {
                text: &rest[..len],
                span: SourceSpan::new(base + cursor, base + cursor + len),
                kind: DeclarationPieceKind::StringLiteral,
            });
            cursor += len;
            continue;
        }
        if let Some(len) = declaration_identifier_prefix_len(rest) {
            pieces.push(DeclarationPiece {
                text: &rest[..len],
                span: SourceSpan::new(base + cursor, base + cursor + len),
                kind: DeclarationPieceKind::Word,
            });
            cursor += len;
            continue;
        }
        if let Some(len) = declaration_numeral_prefix_len(rest) {
            pieces.push(DeclarationPiece {
                text: &rest[..len],
                span: SourceSpan::new(base + cursor, base + cursor + len),
                kind: DeclarationPieceKind::Numeral,
            });
            cursor += len;
            continue;
        }

        let len = declaration_symbol_prefix_len(rest);
        pieces.push(DeclarationPiece {
            text: &rest[..len],
            span: SourceSpan::new(base + cursor, base + cursor + len),
            kind: DeclarationPieceKind::Symbol,
        });
        cursor += len;
    }
}

fn declaration_identifier_prefix_len(value: &str) -> Option<usize> {
    let mut chars = value.char_indices();
    let (_, first) = chars.next()?;
    if !is_identifier_start(first) {
        return None;
    }
    let mut end = first.len_utf8();
    for (index, ch) in chars {
        if !is_identifier_continue(ch) {
            break;
        }
        end = index + ch.len_utf8();
    }
    Some(end)
}

fn declaration_numeral_prefix_len(value: &str) -> Option<usize> {
    let mut end = 0;
    for (index, ch) in value.char_indices() {
        if !ch.is_ascii_digit() {
            break;
        }
        end = index + ch.len_utf8();
    }
    (end > 0).then_some(end)
}

fn declaration_symbol_prefix_len(value: &str) -> usize {
    let mut end = 0;
    for (index, ch) in value.char_indices() {
        let rest = &value[index..];
        if structural_symbol_prefix(rest)
            .is_some_and(|(symbol, _)| symbol != ":" || index == 0 || rest.starts_with("::"))
            || ch == '"'
            || ch == '\''
            || is_identifier_start(ch)
            || ch.is_ascii_digit()
        {
            break;
        }
        end = index + ch.len_utf8();
    }
    if end == 0 {
        value
            .chars()
            .next()
            .map(char::len_utf8)
            .expect("declaration symbol prefix is called with non-empty input")
    } else {
        end
    }
}

fn structural_symbol_prefix(value: &str) -> Option<(&'static str, usize)> {
    const STRUCTURAL_SYMBOLS: &[&str] = &[
        "...", "->", ":=", "<>", ".{", ".*", ".=", "..", "@[", "[:", ":]", ":", ";", ",", "(", ")",
        "[", "]", "{", "}",
    ];
    STRUCTURAL_SYMBOLS
        .iter()
        .copied()
        .find(|symbol| value.starts_with(symbol))
        .map(|symbol| (symbol, symbol.len()))
}

fn string_literal_piece_len(value: &str) -> Option<usize> {
    let quote = value.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let mut escaped = false;
    for (index, ch) in value[quote.len_utf8()..].char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == quote {
            return Some(quote.len_utf8() + index + ch.len_utf8());
        }
    }
    Some(quote.len_utf8())
}

fn unquote_string_literal(value: &str) -> Option<String> {
    let quote = value.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    if !value.ends_with(quote) || value.len() < quote.len_utf8() * 2 {
        return None;
    }
    let body = &value[quote.len_utf8()..value.len() - quote.len_utf8()];
    let mut output = String::new();
    let mut escaped = false;
    for ch in body.chars() {
        if escaped {
            if !matches!(ch, '"' | '\'' | '\\') {
                return None;
            }
            output.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else {
            output.push(ch);
        }
    }
    (!escaped).then_some(output)
}

fn is_declaration_delimiter(value: &str) -> bool {
    matches!(
        value,
        ":" | ";" | "," | "(" | ")" | "[" | "]" | "{" | "}" | "->" | ":="
    )
}

fn is_declaration_trailing_keyword(value: &str) -> bool {
    matches!(
        value,
        "asymmetry"
            | "coherence"
            | "commutativity"
            | "compatibility"
            | "connectedness"
            | "consistency"
            | "existence"
            | "idempotence"
            | "involutiveness"
            | "irreflexivity"
            | "projectivity"
            | "reducibility"
            | "reduction"
            | "reflexivity"
            | "sethood"
            | "symmetry"
            | "uniqueness"
    )
}

fn is_trailing_proof_block_opener(value: &str) -> bool {
    matches!(value, "case" | "hereby" | "now" | "proof" | "suppose")
}

struct StableFingerprint {
    value: u64,
}

impl StableFingerprint {
    fn new() -> Self {
        Self {
            value: 0xcbf29ce484222325,
        }
    }

    fn write_str(&mut self, value: &str) {
        self.write_usize(value.len());
        for byte in value.as_bytes() {
            self.write_byte(*byte);
        }
    }

    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }

    fn write_u64(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.write_byte(byte);
        }
    }

    fn write_byte(&mut self, byte: u8) {
        self.value ^= u64::from(byte);
        self.value = self.value.wrapping_mul(0x100000001b3);
    }

    fn finish(self) -> u64 {
        self.value
    }
}

#[cfg(test)]
mod optimization_tests {
    use super::*;
    use crate::raw_lexer::scan_raw;

    #[test]
    fn indexed_local_candidates_match_scan_oracle() {
        let mut local = LocalLexicalDeclarations::empty();
        for (rank, spelling, activation, head) in [
            (7, "++", 40, 20),
            (2, "+", 0, 9),
            (5, "++", 10, 20),
            (1, "+++", 30, 21),
            (4, "", 0, 20),
            (3, "é+", 10, 20),
        ] {
            local.user_symbols.push(LocalUserSymbolDeclaration {
                spelling: spelling.to_owned(),
                symbol_id: SymbolId::new(format!("local#{rank}")),
                source_module: ModuleId::new("local"),
                export_rank: ExportRank(rank),
                kind: UserSymbolKind::Functor,
                arity: UserSymbolArity::exact(2),
                operator: None,
                declared_at: SourceSpan::new(head, head + spelling.len()),
                activation_start: activation,
            });
        }
        local.user_symbols.push(local.user_symbols[2].clone());
        let mut environment = build_lexical_environment(&[], &[]).unwrap();
        for spelling in ["+", "++", "++++"] {
            let mut candidate = local.user_symbols[0].candidate();
            candidate.spelling = spelling.to_owned();
            candidate.import_ordinal = 0;
            environment.user_symbols.insert(candidate).unwrap();
        }
        for local in [&local, &LocalLexicalDeclarations::empty()] {
            let index = LocalSpellingIndex::new(local);
            for input in ["++tail", "+++", "++++", "é+", "", "z"] {
                for start in 0..=input.len() + 1 {
                    for position in [0, 9, 10, 19, 20, 21, 22, 29, 30, 39, 40, 41] {
                        assert_eq!(
                            index.matching_candidates(input, start, |declaration| {
                                declaration.activation_start <= position
                            }),
                            local.longest_user_symbol_at(input, start, position),
                        );
                        assert_eq!(
                            index.longest_at(&environment, input, start, position),
                            environment
                                .longest_user_symbol_at_position(input, start, position, local),
                        );
                        assert_eq!(
                            index.declared_at(input, start, position),
                            local.declared_user_symbols_starting_at(input, start, position),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn long_local_spelling_index_has_bounded_drop_depth() {
        let raw = scan_raw("func F: local(X) -> set equals X;").unwrap();
        let mut local = collect_local_lexical_declarations(&raw, ModuleId::new("local"));
        assert_eq!(local.user_symbols.len(), 1);
        let declaration = &mut local.user_symbols[0];
        declaration.spelling = "a".repeat(100_000);
        declaration.activation_start = 0;
        let environment = build_lexical_environment(&[], &[]).unwrap();
        let index = LocalSpellingIndex::new(&local);
        assert_eq!(
            index.longest_at(&environment, &local.user_symbols[0].spelling, 0, 0),
            local.longest_user_symbol_at(&local.user_symbols[0].spelling, 0, 0),
        );
        drop(index);
        let empty = RawTokenStream::new(Vec::new());
        assert!(
            crate::disambiguate_with_local_declarations(
                &empty,
                &environment,
                &local,
                &crate::ParserLexContext::general(),
                &build_scope_skeleton(&empty),
            )
            .tokens()
            .is_empty()
        );
    }

    #[test]
    fn declaration_pieces_borrow_raw_source_ranges() {
        let source = "@[note] func x ++ y -> set equals x;\nprefix_operator(\"++\", 80);";
        let raw = scan_raw(source).unwrap();
        let pieces = declaration_pieces(&raw);
        assert!(
            pieces
                .iter()
                .any(|piece| piece.kind == DeclarationPieceKind::StringLiteral)
        );
        assert!(
            pieces
                .iter()
                .any(|piece| piece.kind == DeclarationPieceKind::Numeral)
        );
        for piece in pieces {
            let token = raw
                .tokens
                .iter()
                .find(|token| {
                    token.span.start <= piece.span.start && piece.span.end <= token.span.end
                })
                .unwrap();
            let start = piece.span.start - token.span.start;
            let end = piece.span.end - token.span.start;
            assert_eq!(piece.text, &source[piece.span.start..piece.span.end]);
            assert_eq!(piece.text.as_ptr(), token.lexeme[start..end].as_ptr());
        }
    }
}
