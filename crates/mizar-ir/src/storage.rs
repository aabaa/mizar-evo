//! Immutable phase-output storage and typed handles.
//!
//! This module is specified in
//! [`storage.md`](../../../../doc/design/mizar-ir/en/storage.md).

use std::{
    any::{Any, TypeId, type_name},
    collections::{HashMap, HashSet, VecDeque},
    error::Error,
    fmt,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    marker::PhantomData,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use mizar_session::{BuildSnapshotId, Hash};

use crate::identity::{
    IdentityError, OutputKind, PhaseOutputId, PhaseOutputLineage, PipelinePhase, WorkUnit,
};

/// Default canonical payload size above which outputs spill to blobs.
pub const DEFAULT_BLOB_SPILL_THRESHOLD: usize = 64 * 1024;

const MAX_ACTIVE_DECODED_SLOTS: usize = 16;

/// Storage schema version for a phase-output payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, std::hash::Hash)]
pub struct SchemaVersion(u32);

/// Storage slot id. Slot ids are process-local and never stable identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, std::hash::Hash)]
pub struct OutputSlotId(u64);

/// Storage generation used to reject stale handles if a future task reuses
/// storage internals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, std::hash::Hash)]
pub struct StorageGeneration(u64);

/// Content-addressed internal blob id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, std::hash::Hash)]
pub struct ContentBlobId(Hash);

/// Storage placement policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoragePolicy {
    /// Canonical payload bytes above this threshold spill to blobs.
    pub blob_spill_threshold: usize,
}

/// Payload placement recorded on a sealed handle.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoragePlacement {
    /// Payload is stored as an in-memory typed value.
    Resident,
    /// Payload canonical bytes are stored in an internal content-addressed blob.
    Blob {
        /// Blob id.
        blob: ContentBlobId,
        /// Canonical byte length.
        len: usize,
    },
}

/// Side-table record stored beside a sealed output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideTableRecord {
    /// Side-table domain, such as `source-map` or `diagnostic`.
    pub domain: String,
    /// Producer-local stable key.
    pub key: String,
    /// Digest of the side-table payload.
    pub digest: Hash,
}

/// Side tables attached to one sealed phase output.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IrSideTables {
    /// Source-map and source-range records.
    pub source_maps: Vec<SideTableRecord>,
    /// Diagnostic records or diagnostic identifiers.
    pub diagnostics: Vec<SideTableRecord>,
    /// Explanation request references.
    pub explanation_refs: Vec<SideTableRecord>,
    /// Documentation attachment identifiers.
    pub documentation_attachments: Vec<SideTableRecord>,
}

/// Input for allocating a private pending output slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocateSlotInput {
    /// Snapshot that owns the output.
    pub snapshot: BuildSnapshotId,
    /// Producing phase.
    pub phase: PipelinePhase,
    /// Producing work unit.
    pub work_unit: WorkUnit,
    /// Runtime output kind tag.
    pub output_kind: OutputKind,
    /// Payload schema version.
    pub schema_version: SchemaVersion,
}

/// A producer-private pending output slot.
///
/// Cloning this value does not clone storage. It only copies the capability to
/// attempt sealing the same pending slot; storage still accepts exactly one
/// seal.
#[derive(Debug)]
pub struct PendingOutputSlot<T> {
    id: OutputSlotId,
    snapshot: BuildSnapshotId,
    phase: PipelinePhase,
    work_unit: WorkUnit,
    output_kind: OutputKind,
    schema_version: SchemaVersion,
    generation: StorageGeneration,
    marker: PhantomData<fn() -> T>,
}

/// Input for sealing a pending output slot.
#[derive(Debug)]
pub struct SealOutputInput<T> {
    /// Pending slot allocated for this output.
    pub slot: PendingOutputSlot<T>,
    /// Registered output lineage.
    pub lineage: PhaseOutputLineage,
    /// Side tables to store beside the payload.
    pub side_tables: IrSideTables,
    /// Complete immutable payload.
    pub payload: T,
}

/// Input for sealing a pending output from canonical bytes.
pub struct SealBlobOutputInput<T> {
    /// Pending slot allocated for this output.
    pub slot: PendingOutputSlot<T>,
    /// Registered output lineage.
    pub lineage: PhaseOutputLineage,
    /// Side tables to store beside the payload.
    pub side_tables: IrSideTables,
    /// Canonical payload bytes used for blob placement and content addressing.
    pub canonical_bytes: Vec<u8>,
    /// Decoder for reconstructing the typed payload from canonical bytes.
    pub decode: BlobDecoder<T>,
}

/// Input for sealing a complete payload with canonical bytes.
pub struct SealCanonicalOutputInput<T> {
    /// Pending slot allocated for this output.
    pub slot: PendingOutputSlot<T>,
    /// Registered output lineage.
    pub lineage: PhaseOutputLineage,
    /// Side tables to store beside the payload.
    pub side_tables: IrSideTables,
    /// Complete immutable payload.
    pub payload: T,
    /// Canonical payload bytes used for blob placement and content addressing.
    pub canonical_bytes: Vec<u8>,
    /// Decoder for reconstructing the typed payload from blob-backed bytes.
    pub decode: BlobDecoder<T>,
}

/// Typed decoder for blob-backed payloads.
pub struct BlobDecoder<T> {
    decode: TypedBlobDecoder<T>,
}

/// Error returned by a producer-supplied blob decoder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlobDecodeError {
    message: String,
}

/// Explicit owner retaining a sealed output across collection.
#[derive(Debug, Clone, PartialEq, Eq, std::hash::Hash)]
pub struct RetainOwner(String);

/// Input for a collection pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectInput {
    /// Snapshot to collect.
    pub snapshot: BuildSnapshotId,
    /// Outputs protected by caller-owned current roots or active readers.
    pub protected_outputs: Vec<PhaseOutputId>,
}

/// Summary returned by collection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CollectionSummary {
    /// Sealed outputs dropped.
    pub outputs_dropped: usize,
    /// Abandoned pending slots dropped.
    pub abandoned_slots_dropped: usize,
    /// Internal blobs dropped after their last slot disappeared.
    pub blobs_dropped: usize,
    /// Outputs skipped because they still have retain owners.
    pub retained_outputs: usize,
    /// Outputs skipped because the caller protected them.
    pub protected_outputs: usize,
}

/// Erased immutable phase-output handle.
///
/// This handle carries storage and lineage metadata but no typed payload
/// capability. Use [`IrStorageService::typed_handle`] to recover a typed handle
/// after runtime kind and Rust type validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnyPhaseOutputRef {
    slot: OutputSlotId,
    lineage: PhaseOutputLineage,
    schema_version: SchemaVersion,
    generation: StorageGeneration,
    placement: StoragePlacement,
    storage_fingerprint: Option<ContentBlobId>,
}

/// Typed immutable phase-output handle.
///
/// The type parameter is a compile-time expectation. Storage validates the
/// runtime kind tag and stored Rust type before returning a payload.
#[derive(Debug)]
pub struct PhaseOutputRef<T> {
    inner: AnyPhaseOutputRef,
    marker: PhantomData<fn() -> T>,
}

/// Storage service for sealed `mizar-ir` phase outputs.
#[derive(Debug)]
pub struct IrStorageService {
    policy: StoragePolicy,
    encoded_budget: usize,
    decoded_budget: usize,
    encoded_bytes: Arc<AtomicUsize>,
    state: Mutex<StorageState>,
}

#[derive(Debug, Default)]
struct StorageState {
    next_slot_id: u64,
    slots: HashMap<OutputSlotId, SlotRecord>,
    snapshots: HashMap<BuildSnapshotId, HashSet<OutputSlotId>>,
    outputs: HashMap<PhaseOutputId, Vec<OutputSlotId>>,
    output_generations: HashMap<PhaseOutputId, u64>,
    blobs: HashMap<ContentBlobId, Arc<BlobBacking>>,
    blob_refs: HashMap<ContentBlobId, usize>,
    decoded_bytes: usize,
    decoded: VecDeque<(OutputSlotId, Arc<dyn Any + Send + Sync>)>,
    collected_outputs: HashSet<PhaseOutputId>,
}

#[derive(Debug)]
struct SlotRecord {
    snapshot: BuildSnapshotId,
    phase: PipelinePhase,
    work_unit: WorkUnit,
    output_kind: OutputKind,
    schema_version: SchemaVersion,
    generation: StorageGeneration,
    rust_type: TypeId,
    rust_type_name: &'static str,
    retain_owners: HashSet<RetainOwner>,
    state: SlotState,
}

#[derive(Debug)]
enum SlotState {
    Pending,
    Abandoned,
    Sealed(Box<SealedSlot>),
}

#[derive(Debug)]
struct SealedSlot {
    handle: AnyPhaseOutputRef,
    payload: PayloadStorage,
    side_tables: Arc<IrSideTables>,
}

#[derive(Clone)]
enum PayloadStorage {
    Resident(Arc<dyn Any + Send + Sync>),
    Blob {
        blob: ContentBlobId,
        decoder: ErasedBlobDecoder,
    },
}

type ErasedBlobDecoder =
    Arc<dyn Fn(&[u8]) -> Result<Arc<dyn Any + Send + Sync>, BlobDecodeError> + Send + Sync>;
type TypedBlobDecoder<T> = Arc<dyn Fn(&[u8]) -> Result<T, BlobDecodeError> + Send + Sync>;

pub(crate) enum PendingPayload {
    Resident {
        value: Arc<dyn Any + Send + Sync>,
        storage_fingerprint: Option<ContentBlobId>,
    },
    Blob {
        blob: ContentBlobId,
        backing: Arc<BlobBacking>,
        decode: ErasedBlobDecoder,
    },
}

enum PayloadRead {
    Resident(Arc<dyn Any + Send + Sync>),
    Blob {
        output: PhaseOutputId,
        blob: ContentBlobId,
        schema_version: SchemaVersion,
        backing: Arc<BlobBacking>,
        decoder: ErasedBlobDecoder,
    },
}

impl fmt::Debug for PayloadStorage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Resident(_) => formatter.write_str("Resident(..)"),
            Self::Blob { blob, .. } => formatter.debug_struct("Blob").field("blob", blob).finish(),
        }
    }
}

/// Errors reported by IR storage.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StorageError {
    /// The slot is unknown to this storage service.
    UnknownSlot {
        /// Missing slot id.
        slot: OutputSlotId,
    },
    /// The phase output is unknown to this storage service.
    UnknownOutput {
        /// Missing output id.
        output: PhaseOutputId,
    },
    /// The output exists but has not been sealed.
    UnsealedOutput {
        /// Pending slot id.
        slot: OutputSlotId,
    },
    /// The pending slot was abandoned after a failed seal.
    AbandonedOutput {
        /// Abandoned slot id.
        slot: OutputSlotId,
    },
    /// The pending slot has already been sealed.
    AlreadySealed {
        /// Slot id.
        slot: OutputSlotId,
    },
    /// Another sealed slot already owns this output id.
    OutputAlreadyStored {
        /// Output id.
        output: PhaseOutputId,
    },
    /// The pending slot metadata does not match the output lineage.
    MetadataMismatch {
        /// Mismatched metadata field.
        field: &'static str,
    },
    /// The output lineage no longer matches its canonical identity.
    InvalidLineage {
        /// Output id carried by the lineage.
        output: PhaseOutputId,
        /// Identity validation error.
        error: Box<IdentityError>,
    },
    /// The handle or erased handle has the wrong runtime/Rust type.
    TypeMismatch {
        /// Expected Rust type name.
        expected: &'static str,
        /// Stored Rust type name.
        actual: &'static str,
    },
    /// The output was collected.
    CollectedOutput {
        /// Collected output id.
        output: PhaseOutputId,
    },
    /// The handle generation is stale.
    StaleHandle {
        /// Output id from the stale handle.
        output: PhaseOutputId,
    },
    /// A pending output could not write its private blob backing.
    BlobWrite {
        /// Pending slot id.
        slot: OutputSlotId,
    },
    /// A blob-backed payload failed validation or decode.
    CorruptBlob {
        /// Output id.
        output: PhaseOutputId,
    },
}

impl Default for IrStorageService {
    fn default() -> Self {
        Self::with_policy(StoragePolicy::default())
    }
}

impl IrStorageService {
    /// Creates an empty storage service.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an empty storage service with a custom policy.
    pub fn with_policy(policy: StoragePolicy) -> Self {
        Self::with_memory_budgets(policy, usize::MAX, usize::MAX)
    }

    /// Creates storage with encoded resident-byte and decoded canonical-byte limits.
    /// Resident typed values, decoder captures, transient buffers and caller-owned
    /// reads are outside these limits.
    pub fn with_memory_budgets(
        policy: StoragePolicy,
        encoded_bytes: usize,
        decoded_canonical_bytes: usize,
    ) -> Self {
        Self {
            policy,
            encoded_budget: encoded_bytes,
            decoded_budget: decoded_canonical_bytes,
            encoded_bytes: Arc::new(AtomicUsize::new(0)),
            state: Mutex::default(),
        }
    }

    /// Allocates a producer-private pending slot.
    pub fn allocate<T>(&self, input: AllocateSlotInput) -> PendingOutputSlot<T>
    where
        T: Send + Sync + 'static,
    {
        let mut state = self.state.lock().expect("IR storage mutex poisoned");
        let slot = OutputSlotId(state.next_slot_id);
        state.next_slot_id += 1;
        state
            .snapshots
            .entry(input.snapshot)
            .or_default()
            .insert(slot);
        let generation = StorageGeneration(0);
        state.slots.insert(
            slot,
            SlotRecord {
                snapshot: input.snapshot,
                phase: input.phase.clone(),
                work_unit: input.work_unit.clone(),
                output_kind: input.output_kind.clone(),
                schema_version: input.schema_version,
                generation,
                rust_type: TypeId::of::<T>(),
                rust_type_name: type_name::<T>(),
                retain_owners: HashSet::new(),
                state: SlotState::Pending,
            },
        );

        PendingOutputSlot {
            id: slot,
            snapshot: input.snapshot,
            phase: input.phase,
            work_unit: input.work_unit,
            output_kind: input.output_kind,
            schema_version: input.schema_version,
            generation,
            marker: PhantomData,
        }
    }

    /// Seals a pending slot exactly once and returns a typed handle.
    pub fn seal<T>(&self, input: SealOutputInput<T>) -> Result<PhaseOutputRef<T>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        self.seal_with_payload(
            input.slot,
            input.lineage,
            input.side_tables,
            &PendingPayload::Resident {
                value: Arc::new(input.payload),
                storage_fingerprint: None,
            },
            false,
        )
    }

    /// Seals a pending slot from canonical bytes, spilling to a blob when the
    /// configured threshold is exceeded.
    pub fn seal_blob<T>(
        &self,
        input: SealBlobOutputInput<T>,
    ) -> Result<PhaseOutputRef<T>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        let output = input.lineage.output;
        let decode = input.decode.into_erased();
        if input.canonical_bytes.len() <= self.policy.blob_spill_threshold {
            self.validate_pending_before_decode(&input.slot, &input.lineage)?;
            let payload = run_decoder(&decode, &input.canonical_bytes)
                .map_err(|_| StorageError::CorruptBlob { output });
            let payload = match payload {
                Ok(payload) => payload,
                Err(error) => {
                    self.abandon_pending_slot(input.slot.id);
                    return Err(error);
                }
            };
            let storage_fingerprint =
                content_blob_id(input.slot.schema_version, &input.canonical_bytes);
            return self.seal_with_payload(
                input.slot,
                input.lineage,
                input.side_tables,
                &PendingPayload::Resident {
                    value: payload,
                    storage_fingerprint: Some(storage_fingerprint),
                },
                false,
            );
        }

        let payload = self.prepare_blob(
            input.slot.schema_version,
            input.slot.id,
            input.canonical_bytes,
            decode,
        );
        let payload = match payload {
            Ok(payload) => payload,
            Err(error) => {
                self.abandon_pending_slot(input.slot.id);
                return Err(error);
            }
        };
        self.seal_with_payload(
            input.slot,
            input.lineage,
            input.side_tables,
            &payload,
            false,
        )
    }

    /// Seals a complete payload while using canonical bytes for placement.
    pub fn seal_canonical<T>(
        &self,
        input: SealCanonicalOutputInput<T>,
    ) -> Result<PhaseOutputRef<T>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        self.seal_canonical_instance(input, false)
    }

    pub(crate) fn seal_canonical_instance<T>(
        &self,
        input: SealCanonicalOutputInput<T>,
        allow_instance: bool,
    ) -> Result<PhaseOutputRef<T>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        let payload = self.prepare_canonical_payload(
            &input.slot,
            input.payload,
            input.canonical_bytes,
            input.decode,
        );
        let payload = match payload {
            Ok(payload) => payload,
            Err(error) => {
                self.abandon_pending_slot(input.slot.id);
                return Err(error);
            }
        };
        self.seal_with_payload(
            input.slot,
            input.lineage,
            input.side_tables,
            &payload,
            allow_instance,
        )
    }

    pub(crate) fn prepare_canonical_payload<T>(
        &self,
        slot: &PendingOutputSlot<T>,
        payload: T,
        canonical_bytes: Vec<u8>,
        decode: BlobDecoder<T>,
    ) -> Result<PendingPayload, StorageError>
    where
        T: Send + Sync + 'static,
    {
        if canonical_bytes.len() <= self.policy.blob_spill_threshold {
            return Ok(PendingPayload::Resident {
                storage_fingerprint: Some(content_blob_id(slot.schema_version, &canonical_bytes)),
                value: Arc::new(payload),
            });
        }
        self.prepare_blob(
            slot.schema_version,
            slot.id,
            canonical_bytes,
            decode.into_erased(),
        )
    }

    fn prepare_blob(
        &self,
        schema_version: SchemaVersion,
        slot: OutputSlotId,
        canonical_bytes: Vec<u8>,
        decode: ErasedBlobDecoder,
    ) -> Result<PendingPayload, StorageError> {
        let blob = content_blob_id(schema_version, &canonical_bytes);
        let existing = {
            let state = self.state.lock().expect("IR storage mutex poisoned");
            state.blobs.get(&blob).cloned()
        };
        let backing = match existing {
            Some(backing) => backing,
            None => Arc::new(
                BlobBacking::new(
                    canonical_bytes,
                    self.encoded_budget,
                    self.encoded_bytes.clone(),
                )
                .map_err(|_| StorageError::BlobWrite { slot })?,
            ),
        };
        Ok(PendingPayload::Blob {
            blob,
            backing,
            decode,
        })
    }

    pub(crate) fn seal_with_payload<T>(
        &self,
        slot: PendingOutputSlot<T>,
        lineage: PhaseOutputLineage,
        side_tables: IrSideTables,
        payload: &PendingPayload,
        allow_instance: bool,
    ) -> Result<PhaseOutputRef<T>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        let mut state = self.state.lock().expect("IR storage mutex poisoned");
        let slot_id = slot.id;
        let output = lineage.output;

        let existing_slots = state.outputs.get(&output).cloned().unwrap_or_default();
        let mut record = state
            .slots
            .remove(&slot_id)
            .ok_or(StorageError::UnknownSlot { slot: slot_id })?;
        match record.state {
            SlotState::Pending => {}
            SlotState::Abandoned => {
                state.slots.insert(slot_id, record);
                return Err(StorageError::AbandonedOutput { slot: slot_id });
            }
            SlotState::Sealed(_) => {
                state.slots.insert(slot_id, record);
                return Err(StorageError::AlreadySealed { slot: slot_id });
            }
        }

        if !allow_instance && existing_slots.iter().any(|existing| *existing != slot_id) {
            record.state = SlotState::Abandoned;
            state.slots.insert(slot_id, record);
            return Err(StorageError::OutputAlreadyStored { output });
        }

        if let Err(error) = reject_stale_pending(&slot, &record, output) {
            record.state = SlotState::Abandoned;
            state.slots.insert(slot_id, record);
            return Err(error);
        }
        if let Err(error) = reject_lineage_mismatch(&slot, &lineage) {
            record.state = SlotState::Abandoned;
            state.slots.insert(slot_id, record);
            return Err(error);
        }
        if let Err(error) = lineage.validate_identity() {
            record.state = SlotState::Abandoned;
            state.slots.insert(slot_id, record);
            return Err(StorageError::InvalidLineage {
                output,
                error: Box::new(error),
            });
        }

        for existing in existing_slots {
            if let Some(existing) = state.slots.get(&existing) {
                record
                    .retain_owners
                    .extend(existing.retain_owners.iter().cloned());
            }
        }
        let (payload, placement, storage_fingerprint) = build_payload_storage(&mut state, payload);
        let generation = StorageGeneration(*state.output_generations.entry(output).or_insert(0));
        record.generation = generation;
        let handle = AnyPhaseOutputRef {
            slot: slot_id,
            lineage,
            schema_version: slot.schema_version,
            generation,
            placement,
            storage_fingerprint,
        };
        let typed = PhaseOutputRef {
            inner: handle.clone(),
            marker: PhantomData,
        };
        record.state = SlotState::Sealed(Box::new(SealedSlot {
            handle,
            payload,
            side_tables: Arc::new(side_tables),
        }));
        state.outputs.entry(output).or_default().push(slot_id);
        state.slots.insert(slot_id, record);

        Ok(typed)
    }

    fn validate_pending_before_decode<T>(
        &self,
        slot: &PendingOutputSlot<T>,
        lineage: &PhaseOutputLineage,
    ) -> Result<(), StorageError>
    where
        T: Send + Sync + 'static,
    {
        let mut state = self.state.lock().expect("IR storage mutex poisoned");
        let output = lineage.output;
        let existing_slot = state
            .outputs
            .get(&output)
            .and_then(|slots| slots.first())
            .copied();
        let record = state
            .slots
            .get_mut(&slot.id)
            .ok_or(StorageError::UnknownSlot { slot: slot.id })?;
        match record.state {
            SlotState::Pending => {}
            SlotState::Abandoned => return Err(StorageError::AbandonedOutput { slot: slot.id }),
            SlotState::Sealed(_) => return Err(StorageError::AlreadySealed { slot: slot.id }),
        }
        if let Some(existing_slot) = existing_slot
            && existing_slot != slot.id
        {
            record.state = SlotState::Abandoned;
            return Err(StorageError::OutputAlreadyStored { output });
        }
        if let Err(error) = reject_stale_pending(slot, record, output) {
            record.state = SlotState::Abandoned;
            return Err(error);
        }
        if let Err(error) = reject_lineage_mismatch(slot, lineage) {
            record.state = SlotState::Abandoned;
            return Err(error);
        }
        if let Err(error) = lineage.validate_identity() {
            record.state = SlotState::Abandoned;
            return Err(StorageError::InvalidLineage {
                output,
                error: Box::new(error),
            });
        }
        Ok(())
    }

    pub(crate) fn abandon<T>(&self, slot: PendingOutputSlot<T>) -> bool {
        self.abandon_pending_slot(slot.id)
    }

    fn abandon_pending_slot(&self, slot: OutputSlotId) -> bool {
        let mut state = self.state.lock().expect("IR storage mutex poisoned");
        if let Some(record) = state.slots.get_mut(&slot)
            && matches!(record.state, SlotState::Pending)
        {
            record.state = SlotState::Abandoned;
            return true;
        }
        false
    }

    /// Reads a sealed payload through a typed handle.
    pub fn get<T>(&self, handle: &PhaseOutputRef<T>) -> Result<Arc<T>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        let read = {
            let mut state = self.state.lock().expect("IR storage mutex poisoned");
            let record = sealed_record_for_handle(&state, handle.any())?;
            reject_rust_type::<T>(record)?;
            let SlotState::Sealed(sealed) = &record.state else {
                return Err(StorageError::UnsealedOutput {
                    slot: slot_for_handle(&state, handle.any())?,
                });
            };
            let read = payload_read_request(
                &state,
                handle.output(),
                handle.schema_version(),
                &sealed.payload,
            )?;
            if let Some(index) = state
                .decoded
                .iter()
                .position(|(slot, _)| *slot == handle.any().slot)
            {
                let entry = state.decoded.remove(index).expect("cached slot exists");
                let value = entry.1.clone();
                state.decoded.push_back(entry);
                PayloadRead::Resident(value)
            } else {
                read
            }
        };
        let decoded = matches!(read, PayloadRead::Blob { .. });
        let mut payload = read.resolve()?;
        if decoded && payload.is::<T>() {
            let (winner, evicted) = {
                let mut state = self.state.lock().expect("IR storage mutex poisoned");
                // Decoding may reenter storage or race collection. Never repopulate
                // a removed slot, and share a concurrent winner while it is resident.
                if sealed_record_for_handle(&state, handle.any()).is_err() {
                    (None, Vec::new())
                } else if let Some(index) = state
                    .decoded
                    .iter()
                    .position(|(slot, _)| *slot == handle.any().slot)
                {
                    let entry = state.decoded.remove(index).expect("cached slot exists");
                    let winner = entry.1.clone();
                    state.decoded.push_back(entry);
                    (Some(winner), Vec::new())
                } else {
                    let len = match handle.placement() {
                        StoragePlacement::Blob { len, .. } => *len,
                        StoragePlacement::Resident => 0,
                    };
                    let mut evicted = Vec::new();
                    if len <= self.decoded_budget {
                        while state.decoded.len() >= MAX_ACTIVE_DECODED_SLOTS
                            || state.decoded_bytes > self.decoded_budget - len
                        {
                            let entry = state.decoded.pop_front().expect("cached slot exists");
                            state.decoded_bytes -= decoded_weight(&state, entry.0);
                            evicted.push(entry);
                        }
                        state.decoded_bytes += len;
                        state
                            .decoded
                            .push_back((handle.any().slot, payload.clone()));
                    }
                    (None, evicted)
                }
            };
            // Arbitrary payload destructors may also reenter storage.
            if let Some(winner) = winner {
                payload = winner;
            }
            drop(evicted);
        }

        payload
            .downcast::<T>()
            .map_err(|_| StorageError::TypeMismatch {
                expected: type_name::<T>(),
                actual: "unknown",
            })
    }

    /// Returns side tables attached to a sealed typed handle.
    pub fn side_tables<T>(
        &self,
        handle: &PhaseOutputRef<T>,
    ) -> Result<Arc<IrSideTables>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        self.side_tables_by_ref(handle.any())
    }

    /// Returns side tables attached to an erased sealed handle.
    pub fn side_tables_by_ref(
        &self,
        handle: &AnyPhaseOutputRef,
    ) -> Result<Arc<IrSideTables>, StorageError> {
        let state = self.state.lock().expect("IR storage mutex poisoned");
        let record = sealed_record_for_handle(&state, handle)?;
        let SlotState::Sealed(sealed) = &record.state else {
            return Err(StorageError::UnsealedOutput {
                slot: slot_for_handle(&state, handle)?,
            });
        };
        Ok(sealed.side_tables.clone())
    }

    /// Validates that an erased handle still names a sealed output in this
    /// storage service.
    pub fn validate_handle(&self, handle: &AnyPhaseOutputRef) -> Result<(), StorageError> {
        let state = self.state.lock().expect("IR storage mutex poisoned");
        let record = sealed_record_for_handle(&state, handle)?;
        if !matches!(record.state, SlotState::Sealed(_)) {
            return Err(StorageError::UnsealedOutput {
                slot: slot_for_handle(&state, handle)?,
            });
        }
        Ok(())
    }

    /// Validates an erased handle for the requested type and output kind.
    pub fn typed_handle<T>(
        &self,
        handle: &AnyPhaseOutputRef,
        expected_kind: &OutputKind,
    ) -> Result<PhaseOutputRef<T>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        let state = self.state.lock().expect("IR storage mutex poisoned");
        let record = sealed_record_for_handle(&state, handle)?;
        if &record.output_kind != expected_kind {
            return Err(StorageError::TypeMismatch {
                expected: type_name::<T>(),
                actual: record.rust_type_name,
            });
        }
        reject_rust_type::<T>(record)?;
        Ok(PhaseOutputRef {
            inner: handle.clone(),
            marker: PhantomData,
        })
    }

    /// Retains a sealed output for an explicit owner.
    pub fn retain(&self, output: PhaseOutputId, owner: RetainOwner) -> Result<(), StorageError> {
        let mut state = self.state.lock().expect("IR storage mutex poisoned");
        slot_for_output(&state, output)?;
        let slots = state.outputs[&output].clone();
        for slot in slots {
            let record = state
                .slots
                .get_mut(&slot)
                .ok_or(StorageError::UnknownOutput { output })?;
            if !matches!(record.state, SlotState::Sealed(_)) {
                return Err(StorageError::UnsealedOutput { slot });
            }
            record.retain_owners.insert(owner.clone());
        }
        Ok(())
    }

    /// Releases a retain owner; budgeted services evict decoded residency at last use.
    pub fn release(
        &self,
        output: PhaseOutputId,
        owner: &RetainOwner,
    ) -> Result<bool, StorageError> {
        let mut decoded_drops = Vec::new();
        let mut state = self.state.lock().expect("IR storage mutex poisoned");
        slot_for_output(&state, output)?;
        let slots = state.outputs[&output].clone();
        let mut removed = false;
        for slot in slots {
            let record = state
                .slots
                .get_mut(&slot)
                .ok_or(StorageError::UnknownOutput { output })?;
            let owner_removed = record.retain_owners.remove(owner);
            removed |= owner_removed;
            if owner_removed
                && (self.encoded_budget != usize::MAX || self.decoded_budget != usize::MAX)
                && record.retain_owners.is_empty()
                && let Some(index) = state.decoded.iter().position(|(cached, _)| *cached == slot)
            {
                state.decoded_bytes -= decoded_weight(&state, slot);
                decoded_drops.push(state.decoded.remove(index));
            }
        }
        drop(state);
        drop(decoded_drops);
        Ok(removed)
    }

    /// Collects unretained outputs for one snapshot.
    pub fn collect(&self, input: CollectInput) -> CollectionSummary {
        let mut state = self.state.lock().expect("IR storage mutex poisoned");
        let protected = input.protected_outputs.into_iter().collect::<HashSet<_>>();
        let mut summary = CollectionSummary::default();
        let mut drop_slots = Vec::new();
        let mut decoded_drops = Vec::new();

        let snapshot_slots = state
            .snapshots
            .get(&input.snapshot)
            .cloned()
            .unwrap_or_default();
        for slot in snapshot_slots {
            let Some(record) = state.slots.get(&slot) else {
                continue;
            };
            match &record.state {
                SlotState::Pending => {}
                SlotState::Abandoned => drop_slots.push(slot),
                SlotState::Sealed(sealed) => {
                    let output = sealed.handle.output();
                    if !record.retain_owners.is_empty() {
                        summary.retained_outputs += 1;
                    } else if protected.contains(&output) {
                        summary.protected_outputs += 1;
                    } else {
                        drop_slots.push(slot);
                    }
                }
            }
        }
        let mut slot_drops = Vec::new();
        let mut blob_drops = Vec::new();

        for slot in drop_slots {
            if let Some(index) = state
                .decoded
                .iter()
                .position(|(cached_slot, _)| *cached_slot == slot)
            {
                state.decoded_bytes -= decoded_weight(&state, slot);
                decoded_drops.push(state.decoded.remove(index));
            }
            let Some(record) = state.slots.remove(&slot) else {
                continue;
            };
            if let Some(slots) = state.snapshots.get_mut(&input.snapshot) {
                slots.remove(&slot);
                if slots.is_empty() {
                    state.snapshots.remove(&input.snapshot);
                }
            }
            match &record.state {
                SlotState::Pending => {}
                SlotState::Abandoned => {
                    summary.abandoned_slots_dropped += 1;
                }
                SlotState::Sealed(sealed) => {
                    let output = sealed.handle.output();
                    let next_generation = sealed.handle.generation().get() + 1;
                    state
                        .output_generations
                        .entry(output)
                        .and_modify(|generation| *generation = (*generation).max(next_generation))
                        .or_insert(next_generation);
                    if let Some(slots) = state.outputs.get_mut(&output) {
                        slots.retain(|existing| *existing != slot);
                        if slots.is_empty() {
                            state.outputs.remove(&output);
                        }
                    }
                    state.collected_outputs.insert(output);
                    summary.outputs_dropped += 1;
                    if let PayloadStorage::Blob { blob, .. } = &sealed.payload {
                        let references = state
                            .blob_refs
                            .get_mut(blob)
                            .expect("sealed blob references exist");
                        *references -= 1;
                        if *references == 0 {
                            state.blob_refs.remove(blob);
                            if let Some(backing) = state.blobs.remove(blob) {
                                blob_drops.push(backing);
                                summary.blobs_dropped += 1;
                            }
                        }
                    }
                }
            }
            slot_drops.push(record);
        }

        drop(state);
        drop(slot_drops);
        drop(blob_drops);
        drop(decoded_drops);
        summary
    }

    #[cfg(test)]
    fn get_pending_for_test<T>(&self, slot: &PendingOutputSlot<T>) -> Result<Arc<T>, StorageError>
    where
        T: Send + Sync + 'static,
    {
        let state = self.state.lock().expect("IR storage mutex poisoned");
        let record = state
            .slots
            .get(&slot.id)
            .ok_or(StorageError::UnknownSlot { slot: slot.id })?;
        if matches!(record.state, SlotState::Pending) {
            return Err(StorageError::UnsealedOutput { slot: slot.id });
        }
        if matches!(record.state, SlotState::Abandoned) {
            return Err(StorageError::AbandonedOutput { slot: slot.id });
        }
        Err(StorageError::AlreadySealed { slot: slot.id })
    }
}

impl SchemaVersion {
    /// Creates a schema version.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the numeric schema version.
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl ContentBlobId {
    /// Returns the opaque hash backing this blob id.
    pub const fn hash(self) -> Hash {
        self.0
    }
}

impl Default for StoragePolicy {
    fn default() -> Self {
        Self {
            blob_spill_threshold: DEFAULT_BLOB_SPILL_THRESHOLD,
        }
    }
}

impl StoragePolicy {
    /// Creates a storage policy with a custom blob spill threshold.
    pub const fn with_blob_spill_threshold(blob_spill_threshold: usize) -> Self {
        Self {
            blob_spill_threshold,
        }
    }
}

impl<T> BlobDecoder<T> {
    /// Creates a typed blob decoder.
    pub fn new(
        decode: impl Fn(&[u8]) -> Result<T, BlobDecodeError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            decode: Arc::new(decode),
        }
    }

    /// Decodes canonical bytes into a typed payload.
    pub fn decode(&self, bytes: &[u8]) -> Result<T, BlobDecodeError> {
        (self.decode)(bytes)
    }

    fn into_erased(self) -> ErasedBlobDecoder
    where
        T: Send + Sync + 'static,
    {
        let decode = self.decode;
        Arc::new(move |bytes| {
            let value = decode(bytes)?;
            Ok(Arc::new(value) as Arc<dyn Any + Send + Sync>)
        })
    }
}

impl<T> Clone for BlobDecoder<T> {
    fn clone(&self) -> Self {
        Self {
            decode: self.decode.clone(),
        }
    }
}

impl BlobDecodeError {
    /// Creates a blob decode error message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for BlobDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for BlobDecodeError {}

impl RetainOwner {
    /// Creates a retain owner label.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Returns the owner label.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl OutputSlotId {
    /// Returns the process-local slot number.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl StorageGeneration {
    /// Returns the process-local generation number.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl SideTableRecord {
    /// Creates a side-table record.
    pub fn new(domain: impl Into<String>, key: impl Into<String>, digest: Hash) -> Self {
        Self {
            domain: domain.into(),
            key: key.into(),
            digest,
        }
    }
}

impl<T> Clone for PendingOutputSlot<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            snapshot: self.snapshot,
            phase: self.phase.clone(),
            work_unit: self.work_unit.clone(),
            output_kind: self.output_kind.clone(),
            schema_version: self.schema_version,
            generation: self.generation,
            marker: PhantomData,
        }
    }
}

impl<T> PendingOutputSlot<T> {
    /// Returns the process-local slot id.
    pub const fn slot(&self) -> OutputSlotId {
        self.id
    }

    /// Returns the owning snapshot.
    pub const fn snapshot(&self) -> BuildSnapshotId {
        self.snapshot
    }

    /// Returns the producing phase.
    pub fn phase(&self) -> &PipelinePhase {
        &self.phase
    }

    /// Returns the producing work unit.
    pub fn work_unit(&self) -> &WorkUnit {
        &self.work_unit
    }

    /// Returns the runtime output kind.
    pub fn output_kind(&self) -> &OutputKind {
        &self.output_kind
    }

    /// Returns the schema version.
    pub const fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }

    /// Returns the storage generation.
    pub const fn generation(&self) -> StorageGeneration {
        self.generation
    }
}

impl AnyPhaseOutputRef {
    pub(crate) const fn physical_slot(&self) -> OutputSlotId {
        self.slot
    }

    /// Returns the output id.
    pub const fn output(&self) -> PhaseOutputId {
        self.lineage.output
    }

    /// Returns the owning snapshot.
    pub const fn snapshot(&self) -> BuildSnapshotId {
        self.lineage.snapshot
    }

    /// Returns the producing phase.
    pub fn phase(&self) -> &PipelinePhase {
        &self.lineage.phase
    }

    /// Returns the producing work unit.
    pub fn work_unit(&self) -> &WorkUnit {
        &self.lineage.work_unit
    }

    /// Returns the runtime output kind.
    pub fn output_kind(&self) -> &OutputKind {
        &self.lineage.output_kind
    }

    /// Returns the content hash.
    pub const fn content_hash(&self) -> Hash {
        self.lineage.content_hash
    }

    /// Returns the side-table hash.
    pub const fn side_table_hash(&self) -> Hash {
        self.lineage.side_table_hash
    }

    /// Returns the schema version.
    pub const fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }

    /// Returns the storage generation.
    pub const fn generation(&self) -> StorageGeneration {
        self.generation
    }

    /// Returns the payload placement.
    pub const fn placement(&self) -> &StoragePlacement {
        &self.placement
    }

    pub(crate) fn storage_fingerprint(&self) -> Option<Hash> {
        self.storage_fingerprint.map(ContentBlobId::hash)
    }

    /// Returns output lineage.
    pub const fn lineage(&self) -> &PhaseOutputLineage {
        &self.lineage
    }
}

impl<T> Clone for PhaseOutputRef<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            marker: PhantomData,
        }
    }
}

impl<T> PartialEq for PhaseOutputRef<T> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl<T> Eq for PhaseOutputRef<T> {}

impl<T> PhaseOutputRef<T> {
    /// Erases the payload type.
    pub fn erase(&self) -> AnyPhaseOutputRef {
        self.inner.clone()
    }

    /// Borrows the erased handle.
    pub const fn any(&self) -> &AnyPhaseOutputRef {
        &self.inner
    }

    /// Returns the output id.
    pub const fn output(&self) -> PhaseOutputId {
        self.inner.output()
    }

    /// Returns the owning snapshot.
    pub const fn snapshot(&self) -> BuildSnapshotId {
        self.inner.snapshot()
    }

    /// Returns the producing phase.
    pub fn phase(&self) -> &PipelinePhase {
        self.inner.phase()
    }

    /// Returns the producing work unit.
    pub fn work_unit(&self) -> &WorkUnit {
        self.inner.work_unit()
    }

    /// Returns the runtime output kind.
    pub fn output_kind(&self) -> &OutputKind {
        self.inner.output_kind()
    }

    /// Returns the content hash.
    pub const fn content_hash(&self) -> Hash {
        self.inner.content_hash()
    }

    /// Returns the side-table hash.
    pub const fn side_table_hash(&self) -> Hash {
        self.inner.side_table_hash()
    }

    /// Returns the schema version.
    pub const fn schema_version(&self) -> SchemaVersion {
        self.inner.schema_version()
    }

    /// Returns the payload placement.
    pub const fn placement(&self) -> &StoragePlacement {
        self.inner.placement()
    }

    /// Returns output lineage.
    pub const fn lineage(&self) -> &PhaseOutputLineage {
        self.inner.lineage()
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownSlot { slot } => write!(formatter, "unknown IR storage slot `{slot:?}`"),
            Self::UnknownOutput { output } => {
                write!(formatter, "unknown IR phase output `{output:?}`")
            }
            Self::UnsealedOutput { slot } => {
                write!(formatter, "IR storage slot `{slot:?}` has not been sealed")
            }
            Self::AbandonedOutput { slot } => {
                write!(formatter, "IR storage slot `{slot:?}` was abandoned")
            }
            Self::AlreadySealed { slot } => {
                write!(formatter, "IR storage slot `{slot:?}` is already sealed")
            }
            Self::OutputAlreadyStored { output } => {
                write!(formatter, "IR phase output `{output:?}` is already stored")
            }
            Self::MetadataMismatch { field } => {
                write!(formatter, "IR storage metadata mismatch for `{field}`")
            }
            Self::InvalidLineage { output, error } => {
                write!(
                    formatter,
                    "IR storage rejected invalid lineage for `{output:?}`: {error}"
                )
            }
            Self::TypeMismatch { expected, actual } => {
                write!(
                    formatter,
                    "IR storage type mismatch: expected `{expected}`, found `{actual}`"
                )
            }
            Self::CollectedOutput { output } => {
                write!(formatter, "IR phase output `{output:?}` was collected")
            }
            Self::StaleHandle { output } => {
                write!(
                    formatter,
                    "IR phase output handle `{output:?}` has a stale storage generation"
                )
            }
            Self::BlobWrite { slot } => {
                write!(
                    formatter,
                    "IR storage slot `{slot:?}` could not write its blob"
                )
            }
            Self::CorruptBlob { output } => {
                write!(formatter, "IR phase output `{output:?}` has a corrupt blob")
            }
        }
    }
}

impl Error for StorageError {}

fn reject_stale_pending<T>(
    slot: &PendingOutputSlot<T>,
    record: &SlotRecord,
    output: PhaseOutputId,
) -> Result<(), StorageError>
where
    T: 'static,
{
    if record.generation != slot.generation {
        return Err(StorageError::StaleHandle { output });
    }
    if record.rust_type != TypeId::of::<T>() {
        return Err(StorageError::TypeMismatch {
            expected: type_name::<T>(),
            actual: record.rust_type_name,
        });
    }
    Ok(())
}

fn reject_lineage_mismatch<T>(
    slot: &PendingOutputSlot<T>,
    lineage: &PhaseOutputLineage,
) -> Result<(), StorageError> {
    if slot.snapshot != lineage.snapshot {
        return Err(StorageError::MetadataMismatch { field: "snapshot" });
    }
    if slot.phase != lineage.phase {
        return Err(StorageError::MetadataMismatch { field: "phase" });
    }
    if slot.work_unit != lineage.work_unit {
        return Err(StorageError::MetadataMismatch { field: "work_unit" });
    }
    if slot.output_kind != lineage.output_kind {
        return Err(StorageError::MetadataMismatch {
            field: "output_kind",
        });
    }
    Ok(())
}

fn sealed_record_for_handle<'a>(
    state: &'a StorageState,
    handle: &AnyPhaseOutputRef,
) -> Result<&'a SlotRecord, StorageError> {
    let slot = slot_for_handle(state, handle)?;
    let record = state.slots.get(&slot).ok_or(StorageError::UnknownOutput {
        output: handle.output(),
    })?;
    if record.generation != handle.generation {
        return Err(collected_or_stale_error(state, handle));
    }
    if record.snapshot != handle.snapshot() {
        return Err(StorageError::StaleHandle {
            output: handle.output(),
        });
    }
    if record.phase != *handle.phase()
        || record.work_unit != *handle.work_unit()
        || record.output_kind != *handle.output_kind()
        || record.schema_version != handle.schema_version
    {
        return Err(StorageError::StaleHandle {
            output: handle.output(),
        });
    }
    if let SlotState::Sealed(sealed) = &record.state
        && sealed.handle != *handle
    {
        return Err(collected_or_stale_error(state, handle));
    }
    Ok(record)
}

fn slot_for_handle(
    state: &StorageState,
    handle: &AnyPhaseOutputRef,
) -> Result<OutputSlotId, StorageError> {
    if state
        .outputs
        .get(&handle.output())
        .is_some_and(|slots| slots.contains(&handle.slot))
    {
        Ok(handle.slot)
    } else {
        slot_for_output(state, handle.output())?;
        Err(collected_or_stale_error(state, handle))
    }
}

fn slot_for_output(
    state: &StorageState,
    output: PhaseOutputId,
) -> Result<OutputSlotId, StorageError> {
    if let Some(slot) = state
        .outputs
        .get(&output)
        .and_then(|slots| slots.first())
        .copied()
    {
        Ok(slot)
    } else if state.collected_outputs.contains(&output) {
        Err(StorageError::CollectedOutput { output })
    } else {
        Err(StorageError::UnknownOutput { output })
    }
}

fn collected_or_stale_error(state: &StorageState, handle: &AnyPhaseOutputRef) -> StorageError {
    if state
        .output_generations
        .get(&handle.output())
        .is_some_and(|generation| handle.generation().get() < *generation)
        || state.collected_outputs.contains(&handle.output())
    {
        StorageError::CollectedOutput {
            output: handle.output(),
        }
    } else {
        StorageError::StaleHandle {
            output: handle.output(),
        }
    }
}

fn reject_rust_type<T>(record: &SlotRecord) -> Result<(), StorageError>
where
    T: Send + Sync + 'static,
{
    if record.rust_type == TypeId::of::<T>() {
        Ok(())
    } else {
        Err(StorageError::TypeMismatch {
            expected: type_name::<T>(),
            actual: record.rust_type_name,
        })
    }
}

fn build_payload_storage(
    state: &mut StorageState,
    payload: &PendingPayload,
) -> (PayloadStorage, StoragePlacement, Option<ContentBlobId>) {
    match payload {
        PendingPayload::Resident {
            value,
            storage_fingerprint,
        } => (
            PayloadStorage::Resident(value.clone()),
            StoragePlacement::Resident,
            *storage_fingerprint,
        ),
        PendingPayload::Blob {
            blob,
            backing,
            decode,
        } => {
            let len = backing.len();
            state.blobs.entry(*blob).or_insert_with(|| backing.clone());
            *state.blob_refs.entry(*blob).or_default() += 1;
            (
                PayloadStorage::Blob {
                    blob: *blob,
                    decoder: decode.clone(),
                },
                StoragePlacement::Blob { blob: *blob, len },
                Some(*blob),
            )
        }
    }
}

fn decoded_weight(state: &StorageState, slot: OutputSlotId) -> usize {
    match &state.slots[&slot].state {
        SlotState::Sealed(sealed) => match sealed.handle.placement() {
            StoragePlacement::Blob { len, .. } => *len,
            StoragePlacement::Resident => 0,
        },
        _ => 0,
    }
}

fn payload_read_request(
    state: &StorageState,
    output: PhaseOutputId,
    schema_version: SchemaVersion,
    payload: &PayloadStorage,
) -> Result<PayloadRead, StorageError> {
    match payload {
        PayloadStorage::Resident(value) => Ok(PayloadRead::Resident(value.clone())),
        PayloadStorage::Blob { blob, decoder } => {
            let backing = state
                .blobs
                .get(blob)
                .ok_or(StorageError::CorruptBlob { output })?;
            Ok(PayloadRead::Blob {
                output,
                blob: *blob,
                schema_version,
                backing: backing.clone(),
                decoder: decoder.clone(),
            })
        }
    }
}

impl PayloadRead {
    fn resolve(self) -> Result<Arc<dyn Any + Send + Sync>, StorageError> {
        match self {
            Self::Resident(value) => Ok(value),
            Self::Blob {
                output,
                blob,
                schema_version,
                backing,
                decoder,
            } => {
                let mut file_bytes;
                let bytes = match &*backing {
                    BlobBacking::Memory { bytes, .. } => bytes.as_ref(),
                    BlobBacking::File { path, len } => {
                        file_bytes = Vec::new();
                        let file = fs::File::open(path)
                            .map_err(|_| StorageError::CorruptBlob { output })?;
                        file.take((*len as u64).saturating_add(1))
                            .read_to_end(&mut file_bytes)
                            .map_err(|_| StorageError::CorruptBlob { output })?;
                        if file_bytes.len() != *len
                            || content_blob_id(schema_version, &file_bytes) != blob
                        {
                            return Err(StorageError::CorruptBlob { output });
                        }
                        &file_bytes
                    }
                };
                run_decoder(&decoder, bytes).map_err(|_| StorageError::CorruptBlob { output })
            }
        }
    }
}

pub(crate) enum BlobBacking {
    Memory {
        bytes: Box<[u8]>,
        resident_bytes: Arc<AtomicUsize>,
    },
    File {
        path: PathBuf,
        len: usize,
    },
}

impl BlobBacking {
    fn new(bytes: Vec<u8>, budget: usize, resident_bytes: Arc<AtomicUsize>) -> io::Result<Self> {
        if resident_bytes
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                current
                    .checked_add(bytes.len())
                    .filter(|total| *total <= budget)
            })
            .is_ok()
        {
            return Ok(Self::Memory {
                bytes: bytes.into_boxed_slice(),
                resident_bytes,
            });
        }
        static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);
        let directory = std::env::temp_dir();
        #[cfg(test)]
        let directory = SPILL_DIRECTORY
            .with(|override_directory| override_directory.borrow().clone().unwrap_or(directory));
        for _ in 0..16 {
            let path = directory.join(format!(
                "mizar-ir-{}-{}.blob",
                std::process::id(),
                NEXT_FILE.fetch_add(1, Ordering::Relaxed)
            ));
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = match options.open(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            };
            let backing = Self::File {
                path,
                len: bytes.len(),
            };
            let written = file.write_all(&bytes);
            drop(file);
            written?;
            return Ok(backing);
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "private blob file collision",
        ))
    }

    fn len(&self) -> usize {
        match self {
            Self::Memory { bytes, .. } => bytes.len(),
            Self::File { len, .. } => *len,
        }
    }
}

impl fmt::Debug for BlobBacking {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Memory { .. } => "Memory(..)",
            Self::File { .. } => "File(..)",
        })
    }
}

impl Drop for BlobBacking {
    fn drop(&mut self) {
        match self {
            Self::Memory {
                bytes,
                resident_bytes,
            } => {
                resident_bytes.fetch_sub(bytes.len(), Ordering::Relaxed);
            }
            Self::File { path, .. } => {
                let _ = fs::remove_file(path);
            }
        }
    }
}

fn run_decoder(
    decoder: &ErasedBlobDecoder,
    bytes: &[u8],
) -> Result<Arc<dyn Any + Send + Sync>, BlobDecodeError> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decoder(bytes)))
        .map_err(|_| BlobDecodeError::new("blob decoder panicked"))?
}

#[cfg(test)]
thread_local! {
    static SPILL_DIRECTORY: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
    static CONTENT_BLOB_HASH_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) fn content_blob_id(schema_version: SchemaVersion, bytes: &[u8]) -> ContentBlobId {
    #[cfg(test)]
    CONTENT_BLOB_HASH_CALLS.with(|calls| calls.set(calls.get() + 1));
    let mut hasher = mizar_session::domain_hasher("mizar-ir/content-blob/v1");
    hasher.update(&schema_version.get().to_le_bytes());
    hasher.update(&(bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
    ContentBlobId(Hash::from_bytes(*hasher.finalize().as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{NamedInputHash, OutputIdentityInput, SnapshotHandleRegistry};
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn hash(seed: u8) -> Hash {
        Hash::from_bytes([seed; Hash::BYTE_LEN])
    }

    fn snapshot(seed: u8) -> BuildSnapshotId {
        let hex = [seed; Hash::BYTE_LEN]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{hex}"
        ))
        .expect("test snapshot id is valid")
    }

    fn phase() -> PipelinePhase {
        PipelinePhase::new("resolve")
    }

    fn work_unit(name: &str) -> WorkUnit {
        WorkUnit::new(name)
    }

    fn output_kind() -> OutputKind {
        OutputKind::new("ResolvedAst")
    }

    fn allocation(snapshot: BuildSnapshotId, work_unit: &str) -> AllocateSlotInput {
        AllocateSlotInput {
            snapshot,
            phase: phase(),
            work_unit: self::work_unit(work_unit),
            output_kind: output_kind(),
            schema_version: SchemaVersion::new(1),
        }
    }

    fn lineage(snapshot: BuildSnapshotId, work_unit: &str, content_seed: u8) -> PhaseOutputLineage {
        let registry = SnapshotHandleRegistry::new();
        registry.register_snapshot(snapshot);
        registry
            .register_output(OutputIdentityInput {
                snapshot,
                phase: phase(),
                work_unit: self::work_unit(work_unit),
                output_kind: output_kind(),
                content_hash: hash(content_seed),
                side_table_hash: hash(80),
                parents: Vec::new(),
                named_input_hashes: vec![NamedInputHash {
                    name: "source".to_owned(),
                    domain: "test".to_owned(),
                    digest: hash(81),
                }],
            })
            .expect("output lineage is registered")
    }

    #[test]
    fn access_before_seal_fails() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(1);
        let pending = storage.allocate::<String>(allocation(snapshot, "unit"));

        let error = storage
            .get_pending_for_test(&pending)
            .expect_err("pending outputs are not readable");

        assert_eq!(
            error,
            StorageError::UnsealedOutput {
                slot: pending.slot(),
            }
        );
    }

    #[test]
    fn double_seal_is_rejected_and_first_value_remains() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(2);
        let pending = storage.allocate::<String>(allocation(snapshot, "unit"));
        let first = storage
            .seal(SealOutputInput {
                slot: pending.clone(),
                lineage: lineage(snapshot, "unit", 10),
                side_tables: IrSideTables::default(),
                payload: "first".to_owned(),
            })
            .expect("first seal succeeds");

        let error = storage
            .seal(SealOutputInput {
                slot: pending.clone(),
                lineage: lineage(snapshot, "unit", 10),
                side_tables: IrSideTables::default(),
                payload: "second".to_owned(),
            })
            .expect_err("second seal must fail");

        assert_eq!(
            error,
            StorageError::AlreadySealed {
                slot: pending.slot(),
            }
        );
        assert_eq!(
            &*storage.get(&first).expect("first payload remains"),
            "first"
        );
    }

    #[test]
    fn handle_typing_round_trips_payload_and_metadata() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(3);
        let pending = storage.allocate::<Vec<u8>>(allocation(snapshot, "unit"));
        let lineage = lineage(snapshot, "unit", 11);
        let handle = storage
            .seal(SealOutputInput {
                slot: pending,
                lineage: lineage.clone(),
                side_tables: IrSideTables::default(),
                payload: vec![1, 2, 3],
            })
            .expect("seal succeeds");

        assert_eq!(
            *storage.get(&handle).expect("payload round-trips"),
            vec![1, 2, 3]
        );
        let first = storage.get(&handle).expect("resident payload remains");
        assert!(Arc::ptr_eq(&first, &storage.get(&handle).unwrap()));
        assert_eq!(handle.output(), lineage.output);
        assert_eq!(handle.snapshot(), snapshot);
        assert_eq!(handle.lineage(), &lineage);
        assert_eq!(handle.schema_version(), SchemaVersion::new(1));
    }

    #[test]
    fn erased_handle_rejects_wrong_type() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(4);
        let pending = storage.allocate::<String>(allocation(snapshot, "unit"));
        let handle = storage
            .seal(SealOutputInput {
                slot: pending,
                lineage: lineage(snapshot, "unit", 12),
                side_tables: IrSideTables::default(),
                payload: "text".to_owned(),
            })
            .expect("seal succeeds");
        let erased = handle.erase();

        let error = storage
            .typed_handle::<Vec<u8>>(&erased, &output_kind())
            .expect_err("wrong Rust payload type must fail");

        assert!(matches!(error, StorageError::TypeMismatch { .. }));
    }

    #[test]
    fn wrong_output_kind_is_rejected_before_typed_handle_recovery() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(5);
        let pending = storage.allocate::<String>(allocation(snapshot, "unit"));
        let handle = storage
            .seal(SealOutputInput {
                slot: pending,
                lineage: lineage(snapshot, "unit", 13),
                side_tables: IrSideTables::default(),
                payload: "text".to_owned(),
            })
            .expect("seal succeeds");

        let error = storage
            .typed_handle::<String>(&handle.erase(), &OutputKind::new("TypedAst"))
            .expect_err("wrong runtime kind must fail");

        assert!(matches!(error, StorageError::TypeMismatch { .. }));
    }

    #[test]
    fn seal_rejects_lineage_metadata_mismatch() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(6);
        let pending = storage.allocate::<String>(allocation(snapshot, "allocated"));

        let error = storage
            .seal(SealOutputInput {
                slot: pending,
                lineage: lineage(snapshot, "different", 14),
                side_tables: IrSideTables::default(),
                payload: "text".to_owned(),
            })
            .expect_err("lineage must match pending slot metadata");

        assert_eq!(error, StorageError::MetadataMismatch { field: "work_unit" });
    }

    #[test]
    fn failed_first_seal_abandons_pending_slot() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(9);
        let pending = storage.allocate::<String>(allocation(snapshot, "allocated"));

        let error = storage
            .seal(SealOutputInput {
                slot: pending.clone(),
                lineage: lineage(snapshot, "different", 17),
                side_tables: IrSideTables::default(),
                payload: "wrong".to_owned(),
            })
            .expect_err("lineage mismatch fails the first seal");
        assert_eq!(error, StorageError::MetadataMismatch { field: "work_unit" });

        let abandoned = storage
            .seal(SealOutputInput {
                slot: pending.clone(),
                lineage: lineage(snapshot, "allocated", 18),
                side_tables: IrSideTables::default(),
                payload: "correct".to_owned(),
            })
            .expect_err("abandoned pending slot must not be reused");

        assert_eq!(
            abandoned,
            StorageError::AbandonedOutput {
                slot: pending.slot(),
            }
        );
    }

    #[test]
    fn seal_rejects_lineage_that_no_longer_matches_output_id() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(10);
        let pending = storage.allocate::<String>(allocation(snapshot, "unit"));
        let mut mutated = lineage(snapshot, "unit", 19);
        mutated.content_hash = hash(200);

        let error = storage
            .seal(SealOutputInput {
                slot: pending.clone(),
                lineage: mutated,
                side_tables: IrSideTables::default(),
                payload: "tampered".to_owned(),
            })
            .expect_err("mutated lineage must fail identity validation");

        assert!(matches!(error, StorageError::InvalidLineage { .. }));
        assert_eq!(
            storage
                .seal(SealOutputInput {
                    slot: pending.clone(),
                    lineage: lineage(snapshot, "unit", 20),
                    side_tables: IrSideTables::default(),
                    payload: "correct".to_owned(),
                })
                .expect_err("failed seal abandons the slot"),
            StorageError::AbandonedOutput {
                slot: pending.slot(),
            }
        );
    }

    #[test]
    fn sealed_side_tables_round_trip() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(7);
        let pending = storage.allocate::<String>(allocation(snapshot, "unit"));
        let side_tables = IrSideTables {
            source_maps: vec![SideTableRecord::new("source-map", "Main", hash(90))],
            diagnostics: vec![SideTableRecord::new("diagnostic", "D001", hash(91))],
            explanation_refs: Vec::new(),
            documentation_attachments: Vec::new(),
        };
        let handle = storage
            .seal(SealOutputInput {
                slot: pending,
                lineage: lineage(snapshot, "unit", 15),
                side_tables: side_tables.clone(),
                payload: "text".to_owned(),
            })
            .expect("seal succeeds");

        assert_eq!(
            &*storage
                .side_tables(&handle)
                .expect("side tables round-trip"),
            &side_tables
        );
    }

    #[test]
    fn storage_handles_are_not_proof_or_trust_authority() {
        #[derive(Debug)]
        struct ProofShapedPayload {
            accepted: bool,
            trusted: bool,
            kernel_policy: &'static str,
        }

        let storage = IrStorageService::new();
        let snapshot = snapshot(8);
        let pending = storage.allocate::<ProofShapedPayload>(allocation(snapshot, "unit"));
        let handle = storage
            .seal(SealOutputInput {
                slot: pending,
                lineage: lineage(snapshot, "unit", 16),
                side_tables: IrSideTables::default(),
                payload: ProofShapedPayload {
                    accepted: true,
                    trusted: true,
                    kernel_policy: "strict",
                },
            })
            .expect("proof-shaped payload can be stored as opaque IR");
        let erased = handle.erase();
        let stored = storage
            .get(&handle)
            .expect("typed payload remains an internal value");

        assert!(stored.accepted);
        assert!(stored.trusted);
        assert_eq!(stored.kernel_policy, "strict");

        let handle_metadata = format!("{erased:?}");
        for forbidden in ["accepted", "trusted", "kernel", "policy"] {
            assert!(
                !handle_metadata.contains(forbidden),
                "storage handle metadata must not expose or promote `{forbidden}` authority"
            );
        }
    }

    #[test]
    fn blob_spill_round_trips_by_content_hash() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(3));
        let snapshot = snapshot(11);
        let payload = vec![1, 2, 3, 4];
        let calls = Arc::new(AtomicUsize::new(0));
        let decoder_calls = calls.clone();
        let handle = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "blob")),
                lineage: lineage(snapshot, "blob", 21),
                side_tables: IrSideTables::default(),
                canonical_bytes: payload.clone(),
                decode: BlobDecoder::new(move |bytes| {
                    decoder_calls.fetch_add(1, Ordering::SeqCst);
                    Ok(bytes.to_vec())
                }),
            })
            .expect("blob-backed seal succeeds");

        let StoragePlacement::Blob { blob, len } = handle.placement() else {
            panic!("payload over threshold must be blob-backed");
        };

        assert_eq!(*len, payload.len());
        assert_eq!(*blob, content_blob_id(SchemaVersion::new(1), &payload));
        let first = storage.get(&handle).expect("blob payload decodes");
        assert_eq!(*first, payload);
        let hashes = CONTENT_BLOB_HASH_CALLS.with(|calls| calls.get());
        for _ in 0..8 {
            assert!(Arc::ptr_eq(&first, &storage.get(&handle).unwrap()));
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(CONTENT_BLOB_HASH_CALLS.with(|calls| calls.get()), hashes);
    }

    #[test]
    fn blob_decode_failures_are_fail_closed() {
        let snapshot = snapshot(14);
        let below_threshold =
            IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(usize::MAX));
        let seal_error = below_threshold
            .seal_blob(SealBlobOutputInput::<String> {
                slot: below_threshold.allocate::<String>(allocation(snapshot, "below")),
                lineage: lineage(snapshot, "below", 27),
                side_tables: IrSideTables::default(),
                canonical_bytes: b"not-decodable".to_vec(),
                decode: BlobDecoder::new(|_| Err(BlobDecodeError::new("decode failed"))),
            })
            .expect_err("below-threshold decode failures fail during seal");
        assert!(matches!(seal_error, StorageError::CorruptBlob { .. }));

        let blob_backed =
            IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let calls = Arc::new(AtomicUsize::new(0));
        let decoder_calls = calls.clone();
        let handle = blob_backed
            .seal_blob(SealBlobOutputInput::<String> {
                slot: blob_backed.allocate::<String>(allocation(snapshot, "above")),
                lineage: lineage(snapshot, "above", 28),
                side_tables: IrSideTables::default(),
                canonical_bytes: b"stored-but-not-decodable".to_vec(),
                decode: BlobDecoder::new(move |_| {
                    decoder_calls.fetch_add(1, Ordering::SeqCst);
                    Err(BlobDecodeError::new("decode failed"))
                }),
            })
            .expect("above-threshold seal stores the blob before decode");

        for _ in 0..2 {
            assert!(matches!(
                blob_backed.get(&handle),
                Err(StorageError::CorruptBlob { output }) if output == handle.output()
            ));
        }
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn blob_decoder_panic_is_fail_closed_without_poisoning_storage() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let snapshot = snapshot(20);
        let calls = Arc::new(AtomicUsize::new(0));
        let decoder_calls = calls.clone();
        let handle = storage
            .seal_blob(SealBlobOutputInput::<String> {
                slot: storage.allocate::<String>(allocation(snapshot, "panic")),
                lineage: lineage(snapshot, "panic", 36),
                side_tables: IrSideTables::default(),
                canonical_bytes: b"panic".to_vec(),
                decode: BlobDecoder::new(move |_| {
                    decoder_calls.fetch_add(1, Ordering::SeqCst);
                    panic!("decoder panic")
                }),
            })
            .expect("blob-backed seal does not run the decoder");

        for _ in 0..2 {
            assert!(matches!(
                storage.get(&handle),
                Err(StorageError::CorruptBlob { output }) if output == handle.output()
            ));
        }
        assert_eq!(calls.load(Ordering::SeqCst), 2);

        let after = storage
            .seal(SealOutputInput {
                slot: storage.allocate::<String>(allocation(snapshot, "after-panic")),
                lineage: lineage(snapshot, "after-panic", 37),
                side_tables: IrSideTables::default(),
                payload: "after".to_owned(),
            })
            .expect("storage mutex was not poisoned by decoder panic");
        assert_eq!(&*storage.get(&after).expect("storage still works"), "after");
    }

    #[test]
    fn blob_decoder_can_reenter_storage_without_deadlock() {
        let storage = Arc::new(IrStorageService::with_policy(
            StoragePolicy::with_blob_spill_threshold(0),
        ));
        let snapshot = snapshot(21);
        let anchor = storage
            .seal(SealOutputInput {
                slot: storage.allocate::<String>(allocation(snapshot, "anchor")),
                lineage: lineage(snapshot, "anchor", 38),
                side_tables: IrSideTables::default(),
                payload: "anchor".to_owned(),
            })
            .expect("anchor output seals");
        let barrier = Arc::new(Barrier::new(2));
        let calls = Arc::new(AtomicUsize::new(0));
        let decoder_calls = calls.clone();
        let reentrant_storage = storage.clone();
        let reentrant_anchor = anchor.clone();
        let blob = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "reentrant")),
                lineage: lineage(snapshot, "reentrant", 39),
                side_tables: IrSideTables::default(),
                canonical_bytes: vec![7, 7, 7, 7],
                decode: BlobDecoder::new(move |bytes| {
                    decoder_calls.fetch_add(1, Ordering::SeqCst);
                    barrier.wait();
                    let anchor = reentrant_storage
                        .get(&reentrant_anchor)
                        .map_err(|error| BlobDecodeError::new(error.to_string()))?;
                    assert_eq!(&*anchor, "anchor");
                    Ok(bytes.to_vec())
                }),
            })
            .expect("blob output seals");

        let (first, second) = std::thread::scope(|scope| {
            let first = scope.spawn(|| storage.get(&blob).unwrap());
            let second = scope.spawn(|| storage.get(&blob).unwrap());
            (first.join().unwrap(), second.join().unwrap())
        });
        assert_eq!(*first, vec![7, 7, 7, 7]);
        assert!(Arc::ptr_eq(&first, &second));
        assert!(Arc::ptr_eq(&first, &storage.get(&blob).unwrap()));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn equal_blob_bytes_keep_schema_type_and_snapshot_decoders_isolated() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let mut strings = Vec::new();
        for (seed, schema, context) in [(70, 1, "first"), (70, 2, "schema"), (71, 1, "snapshot")] {
            let snapshot = snapshot(seed);
            let mut input = allocation(snapshot, context);
            input.schema_version = SchemaVersion::new(schema);
            let handle = storage
                .seal_blob(SealBlobOutputInput {
                    slot: storage.allocate::<String>(input),
                    lineage: lineage(snapshot, context, seed),
                    side_tables: IrSideTables::default(),
                    canonical_bytes: b"equal".to_vec(),
                    decode: BlobDecoder::new(move |_| Ok(context.to_owned())),
                })
                .unwrap();
            let value = storage.get(&handle).unwrap();
            assert_eq!(&*value, context);
            strings.push((handle, value));
        }
        let bytes = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot(70), "bytes")),
                lineage: lineage(snapshot(70), "bytes", 72),
                side_tables: IrSideTables::default(),
                canonical_bytes: b"equal".to_vec(),
                decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
            })
            .unwrap();
        assert_eq!(&*storage.get(&bytes).unwrap(), b"equal");
        let wrong_type = PhaseOutputRef::<String> {
            inner: bytes.inner.clone(),
            marker: PhantomData,
        };
        assert!(matches!(
            storage.get(&wrong_type),
            Err(StorageError::TypeMismatch { .. })
        ));
        for (handle, value) in strings {
            assert!(Arc::ptr_eq(&value, &storage.get(&handle).unwrap()));
            let mut wrong_schema = handle.clone();
            wrong_schema.inner.schema_version = SchemaVersion::new(99);
            assert!(matches!(
                storage.get(&wrong_schema),
                Err(StorageError::StaleHandle { .. })
            ));
        }
    }

    #[test]
    fn decoded_blob_lru_refreshes_and_releases_only_storage_ownership() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let snapshot = snapshot(73);
        let calls = Arc::new(AtomicUsize::new(0));
        let mut handles = Vec::new();
        let mut callers = Vec::new();
        for index in 0..17 {
            let name = format!("lru-{index}");
            let decoder_calls = calls.clone();
            let handle = storage
                .seal_blob(SealBlobOutputInput {
                    slot: storage.allocate::<Vec<u8>>(allocation(snapshot, &name)),
                    lineage: lineage(snapshot, &name, index),
                    side_tables: IrSideTables::default(),
                    canonical_bytes: vec![index],
                    decode: BlobDecoder::new(move |bytes| {
                        decoder_calls.fetch_add(1, Ordering::SeqCst);
                        Ok(bytes.to_vec())
                    }),
                })
                .unwrap();
            if index == 16 {
                assert!(Arc::ptr_eq(&callers[0], &storage.get(&handles[0]).unwrap()));
            }
            callers.push(storage.get(&handle).unwrap());
            handles.push(handle);
        }
        assert_eq!(calls.load(Ordering::SeqCst), 17);
        assert_eq!(Arc::strong_count(&callers[0]), 2);
        assert_eq!(Arc::strong_count(&callers[1]), 1);
        assert_eq!(*callers[1], vec![1]);
        let second_oldest = Arc::downgrade(&callers[2]);
        drop(callers.remove(2));
        let reread = storage.get(&handles[1]).unwrap();
        assert_eq!(*reread, vec![1]);
        assert!(!Arc::ptr_eq(&reread, &callers[1]));
        assert_eq!(calls.load(Ordering::SeqCst), 18);
        assert!(second_oldest.upgrade().is_none());
    }

    #[test]
    fn collection_during_blob_decode_does_not_publish_removed_slot() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let snapshot = snapshot(74);
        let barrier = Arc::new(Barrier::new(2));
        let decoder_barrier = barrier.clone();
        let alive = Arc::new(());
        let decoder_alive = alive.clone();
        let handle = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Arc<()>>(allocation(snapshot, "race")),
                lineage: lineage(snapshot, "race", 74),
                side_tables: IrSideTables::default(),
                canonical_bytes: b"race".to_vec(),
                decode: BlobDecoder::new(move |_| {
                    decoder_barrier.wait();
                    decoder_barrier.wait();
                    Ok(decoder_alive.clone())
                }),
            })
            .unwrap();
        std::thread::scope(|scope| {
            let read = scope.spawn(|| storage.get(&handle));
            barrier.wait();
            let summary = storage.collect(CollectInput {
                snapshot,
                protected_outputs: Vec::new(),
            });
            assert_eq!(summary.outputs_dropped, 1);
            barrier.wait();
            let captured = read
                .join()
                .unwrap()
                .expect("in-flight read keeps captured bytes");
            assert!(Arc::ptr_eq(captured.as_ref(), &alive));
            assert!(storage.state.lock().unwrap().decoded.is_empty());
        });
        assert_eq!(Arc::strong_count(&alive), 1);
        assert!(matches!(
            storage.get(&handle),
            Err(StorageError::CollectedOutput { .. })
        ));
    }

    #[test]
    fn decoded_payload_destructors_run_outside_storage_lock() {
        struct Payload(std::sync::Weak<IrStorageService>, Arc<AtomicUsize>);
        impl Drop for Payload {
            fn drop(&mut self) {
                let storage = self.0.upgrade().unwrap();
                assert!(storage.state.try_lock().is_ok());
                self.1.fetch_add(1, Ordering::SeqCst);
            }
        }

        let storage = Arc::new(IrStorageService::with_policy(
            StoragePolicy::with_blob_spill_threshold(0),
        ));
        let snapshot = snapshot(75);
        let drops = Arc::new(AtomicUsize::new(0));
        for index in 0..17 {
            let name = format!("drop-{index}");
            let weak_storage = Arc::downgrade(&storage);
            let observed = drops.clone();
            let barrier = Arc::new(Barrier::new(2));
            let handle = storage
                .seal_blob(SealBlobOutputInput {
                    slot: storage.allocate::<Payload>(allocation(snapshot, &name)),
                    lineage: lineage(snapshot, &name, index),
                    side_tables: IrSideTables::default(),
                    canonical_bytes: vec![index],
                    decode: BlobDecoder::new(move |_| {
                        if index == 0 {
                            barrier.wait();
                        }
                        Ok(Payload(weak_storage.clone(), observed.clone()))
                    }),
                })
                .unwrap();
            if index == 0 {
                std::thread::scope(|scope| {
                    let first = scope.spawn(|| storage.get(&handle).unwrap());
                    let second = scope.spawn(|| storage.get(&handle).unwrap());
                    assert!(Arc::ptr_eq(&first.join().unwrap(), &second.join().unwrap()));
                });
                assert_eq!(drops.load(Ordering::SeqCst), 1);
            } else {
                drop(storage.get(&handle).unwrap());
            }
        }
        assert_eq!(drops.load(Ordering::SeqCst), 2);
        assert_eq!(
            storage
                .collect(CollectInput {
                    snapshot,
                    protected_outputs: Vec::new(),
                })
                .outputs_dropped,
            17
        );
        assert_eq!(drops.load(Ordering::SeqCst), 18);
    }

    #[test]
    fn below_threshold_blob_seal_checks_slot_state_before_decoder() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(100));
        let snapshot = snapshot(23);
        let pending = storage.allocate::<Vec<u8>>(allocation(snapshot, "unit"));
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let first_calls = calls.clone();
        storage
            .seal_blob(SealBlobOutputInput {
                slot: pending.clone(),
                lineage: lineage(snapshot, "unit", 41),
                side_tables: IrSideTables::default(),
                canonical_bytes: vec![1, 2, 3],
                decode: BlobDecoder::new(move |bytes| {
                    first_calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(bytes.to_vec())
                }),
            })
            .expect("first below-threshold seal succeeds");

        let second_calls = calls.clone();
        let error = storage
            .seal_blob(SealBlobOutputInput {
                slot: pending,
                lineage: lineage(snapshot, "unit", 41),
                side_tables: IrSideTables::default(),
                canonical_bytes: vec![1, 2, 3],
                decode: BlobDecoder::new(move |bytes| {
                    second_calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(bytes.to_vec())
                }),
            })
            .expect_err("double seal fails before decoder execution");

        assert!(matches!(error, StorageError::AlreadySealed { .. }));
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[test]
    fn below_threshold_blob_seal_checks_unknown_slot_before_decoder() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(100));
        let foreign = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(100));
        let snapshot = snapshot(24);
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let decoder_calls = calls.clone();
        let error = storage
            .seal_blob(SealBlobOutputInput {
                slot: foreign.allocate::<Vec<u8>>(allocation(snapshot, "foreign")),
                lineage: lineage(snapshot, "foreign", 42),
                side_tables: IrSideTables::default(),
                canonical_bytes: vec![1, 2, 3],
                decode: BlobDecoder::new(move |bytes| {
                    decoder_calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(bytes.to_vec())
                }),
            })
            .expect_err("foreign pending slot fails before decoder execution");

        assert!(matches!(error, StorageError::UnknownSlot { .. }));
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[test]
    fn below_threshold_blob_seal_checks_duplicate_output_before_decoder() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(100));
        let snapshot = snapshot(25);
        let same_lineage = lineage(snapshot, "same", 43);
        storage
            .seal(SealOutputInput {
                slot: storage.allocate::<String>(allocation(snapshot, "same")),
                lineage: same_lineage.clone(),
                side_tables: IrSideTables::default(),
                payload: "first".to_owned(),
            })
            .expect("first output seals");
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let decoder_calls = calls.clone();
        let error = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "same")),
                lineage: same_lineage,
                side_tables: IrSideTables::default(),
                canonical_bytes: vec![1, 2, 3],
                decode: BlobDecoder::new(move |bytes| {
                    decoder_calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(bytes.to_vec())
                }),
            })
            .expect_err("duplicate output fails before decoder execution");

        assert!(matches!(error, StorageError::OutputAlreadyStored { .. }));
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[test]
    fn default_threshold_spills_only_payloads_over_threshold() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(15);
        let at_threshold = vec![1; DEFAULT_BLOB_SPILL_THRESHOLD];
        let over_threshold = vec![2; DEFAULT_BLOB_SPILL_THRESHOLD + 1];

        let resident = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "at-threshold")),
                lineage: lineage(snapshot, "at-threshold", 29),
                side_tables: IrSideTables::default(),
                canonical_bytes: at_threshold.clone(),
                decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
            })
            .expect("threshold-sized payload remains resident");
        let spilled = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "over-threshold")),
                lineage: lineage(snapshot, "over-threshold", 30),
                side_tables: IrSideTables::default(),
                canonical_bytes: over_threshold.clone(),
                decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
            })
            .expect("payload over threshold spills");

        assert!(matches!(resident.placement(), StoragePlacement::Resident));
        assert!(matches!(spilled.placement(), StoragePlacement::Blob { .. }));
        assert_eq!(
            *storage.get(&resident).expect("resident payload decodes"),
            at_threshold
        );
        assert_eq!(
            *storage.get(&spilled).expect("spilled payload decodes"),
            over_threshold
        );
    }

    #[test]
    fn collect_drops_only_unretained_and_unprotected_outputs() {
        let storage = IrStorageService::new();
        let snapshot = snapshot(12);
        let retained = storage
            .seal(SealOutputInput {
                slot: storage.allocate::<String>(allocation(snapshot, "retained")),
                lineage: lineage(snapshot, "retained", 22),
                side_tables: IrSideTables::default(),
                payload: "retained".to_owned(),
            })
            .expect("retained output seals");
        let protected = storage
            .seal(SealOutputInput {
                slot: storage.allocate::<String>(allocation(snapshot, "protected")),
                lineage: lineage(snapshot, "protected", 23),
                side_tables: IrSideTables::default(),
                payload: "protected".to_owned(),
            })
            .expect("protected output seals");
        let dropped = storage
            .seal(SealOutputInput {
                slot: storage.allocate::<String>(allocation(snapshot, "dropped")),
                lineage: lineage(snapshot, "dropped", 24),
                side_tables: IrSideTables::default(),
                payload: "dropped".to_owned(),
            })
            .expect("dropped output seals");
        let owner = RetainOwner::new("lsp-snapshot");
        storage
            .retain(retained.output(), owner.clone())
            .expect("retain succeeds");

        let summary = storage.collect(CollectInput {
            snapshot,
            protected_outputs: vec![protected.output()],
        });

        assert_eq!(
            summary,
            CollectionSummary {
                outputs_dropped: 1,
                abandoned_slots_dropped: 0,
                blobs_dropped: 0,
                retained_outputs: 1,
                protected_outputs: 1,
            }
        );
        assert!(matches!(
            storage.get(&dropped),
            Err(StorageError::CollectedOutput { output }) if output == dropped.output()
        ));
        assert_eq!(
            &*storage.get(&retained).expect("retained output survives"),
            "retained"
        );
        assert_eq!(
            &*storage.get(&protected).expect("protected output survives"),
            "protected"
        );

        assert!(
            storage
                .release(retained.output(), &owner)
                .expect("release succeeds")
        );
        let cleanup = storage.collect(CollectInput {
            snapshot,
            protected_outputs: Vec::new(),
        });
        assert_eq!(cleanup.outputs_dropped, 2);
    }

    #[test]
    fn retained_old_snapshot_output_survives_until_release() {
        let storage = IrStorageService::new();
        let old_snapshot = snapshot(16);
        let new_snapshot = snapshot(17);
        let old = storage
            .seal(SealOutputInput {
                slot: storage.allocate::<String>(allocation(old_snapshot, "old")),
                lineage: lineage(old_snapshot, "old", 31),
                side_tables: IrSideTables::default(),
                payload: "old".to_owned(),
            })
            .expect("old snapshot output seals");
        let _new = storage
            .seal(SealOutputInput {
                slot: storage.allocate::<String>(allocation(new_snapshot, "new")),
                lineage: lineage(new_snapshot, "new", 32),
                side_tables: IrSideTables::default(),
                payload: "new".to_owned(),
            })
            .expect("new snapshot output seals");
        let owner = RetainOwner::new("stale-lsp-snapshot");
        storage
            .retain(old.output(), owner.clone())
            .expect("old output is retained");

        let retained_summary = storage.collect(CollectInput {
            snapshot: old_snapshot,
            protected_outputs: Vec::new(),
        });
        assert_eq!(retained_summary.retained_outputs, 1);
        assert_eq!(
            &*storage
                .get(&old)
                .expect("retained old output survives collection"),
            "old"
        );

        storage
            .release(old.output(), &owner)
            .expect("release succeeds");
        let released_summary = storage.collect(CollectInput {
            snapshot: old_snapshot,
            protected_outputs: Vec::new(),
        });
        assert_eq!(released_summary.outputs_dropped, 1);
        assert!(matches!(
            storage.get(&old),
            Err(StorageError::CollectedOutput { output }) if output == old.output()
        ));
    }

    #[test]
    fn collected_handle_does_not_resurrect_after_same_output_is_resealed() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let snapshot = snapshot(22);
        let same_lineage = lineage(snapshot, "same-output", 40);
        let old = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<String>(allocation(snapshot, "same-output")),
                lineage: same_lineage.clone(),
                side_tables: IrSideTables::default(),
                canonical_bytes: b"same".to_vec(),
                decode: BlobDecoder::new(|_| Ok("old".to_owned())),
            })
            .expect("old output seals");
        let caller = storage.get(&old).expect("old decoded value is warm");
        assert_eq!(Arc::strong_count(&caller), 2);
        let summary = storage.collect(CollectInput {
            snapshot,
            protected_outputs: Vec::new(),
        });
        assert_eq!(summary.outputs_dropped, 1);
        assert_eq!(Arc::strong_count(&caller), 1);
        assert_eq!(&*caller, "old");
        assert!(matches!(
            storage.get(&old),
            Err(StorageError::CollectedOutput { output }) if output == old.output()
        ));

        let new = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<String>(allocation(snapshot, "same-output")),
                lineage: same_lineage,
                side_tables: IrSideTables::default(),
                canonical_bytes: b"same".to_vec(),
                decode: BlobDecoder::new(|_| Ok("new".to_owned())),
            })
            .expect("same output id may be explicitly resealed as a new generation");

        assert_eq!(old.output(), new.output());
        assert_ne!(old.any().generation(), new.any().generation());
        assert!(matches!(
            storage.get(&old),
            Err(StorageError::CollectedOutput { output }) if output == old.output()
        ));
        assert_eq!(&*storage.get(&new).expect("new handle is readable"), "new");
    }

    #[test]
    fn shared_blob_survives_while_any_output_references_it() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let snapshot = snapshot(18);
        let bytes = vec![4, 5, 6, 7];
        let first = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "first")),
                lineage: lineage(snapshot, "first", 33),
                side_tables: IrSideTables::default(),
                canonical_bytes: bytes.clone(),
                decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
            })
            .expect("first blob output seals");
        let second = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "second")),
                lineage: lineage(snapshot, "second", 34),
                side_tables: IrSideTables::default(),
                canonical_bytes: bytes.clone(),
                decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
            })
            .expect("second blob output seals");
        let owner = RetainOwner::new("cache-writer");
        storage
            .retain(second.output(), owner)
            .expect("second output is retained");

        let summary = storage.collect(CollectInput {
            snapshot,
            protected_outputs: Vec::new(),
        });

        assert_eq!(summary.outputs_dropped, 1);
        assert_eq!(summary.blobs_dropped, 0);
        assert!(matches!(
            storage.get(&first),
            Err(StorageError::CollectedOutput { output }) if output == first.output()
        ));
        assert_eq!(
            *storage.get(&second).expect("shared blob remains readable"),
            bytes
        );
    }

    #[test]
    fn blob_handles_and_collection_do_not_create_cache_or_trust_authority() {
        #[derive(Debug)]
        struct CacheProofPayload {
            cache_hit: bool,
            trusted: bool,
            proof_policy: &'static str,
        }

        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let snapshot = snapshot(19);
        let handle = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<CacheProofPayload>(allocation(snapshot, "proofish")),
                lineage: lineage(snapshot, "proofish", 35),
                side_tables: IrSideTables::default(),
                canonical_bytes: b"cache-hit,trusted,strict".to_vec(),
                decode: BlobDecoder::new(|_| {
                    Ok(CacheProofPayload {
                        cache_hit: true,
                        trusted: true,
                        proof_policy: "strict",
                    })
                }),
            })
            .expect("proof/cache-shaped blob can be stored as opaque IR");
        let stored = storage.get(&handle).expect("blob payload decodes");
        assert!(stored.cache_hit);
        assert!(stored.trusted);
        assert_eq!(stored.proof_policy, "strict");

        let handle_debug = format!("{:?}", handle.erase());
        let placement_debug = format!("{:?}", handle.placement());
        let summary_debug = format!(
            "{:?}",
            storage.collect(CollectInput {
                snapshot,
                protected_outputs: vec![handle.output()],
            })
        );
        for forbidden in ["cache_hit", "trusted", "proof_policy", "strict"] {
            assert!(
                !handle_debug.contains(forbidden)
                    && !placement_debug.contains(forbidden)
                    && !summary_debug.contains(forbidden),
                "blob handle/placement/collection metadata must not expose `{forbidden}` authority"
            );
        }
    }

    #[test]
    fn collect_is_idempotent_and_drops_abandoned_slots() {
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let snapshot = snapshot(13);
        let blob = storage
            .seal_blob(SealBlobOutputInput {
                slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "blob")),
                lineage: lineage(snapshot, "blob", 25),
                side_tables: IrSideTables::default(),
                canonical_bytes: vec![9, 9, 9],
                decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
            })
            .expect("blob output seals");
        let pending = storage.allocate::<String>(allocation(snapshot, "bad"));
        assert!(matches!(
            storage.seal(SealOutputInput {
                slot: pending,
                lineage: lineage(snapshot, "different", 26),
                side_tables: IrSideTables::default(),
                payload: "bad".to_owned(),
            }),
            Err(StorageError::MetadataMismatch { .. })
        ));

        let first = storage.collect(CollectInput {
            snapshot,
            protected_outputs: Vec::new(),
        });
        let second = storage.collect(CollectInput {
            snapshot,
            protected_outputs: Vec::new(),
        });

        assert_eq!(first.outputs_dropped, 1);
        assert_eq!(first.abandoned_slots_dropped, 1);
        assert_eq!(first.blobs_dropped, 1);
        assert_eq!(second, CollectionSummary::default());
        assert!(matches!(
            storage.get(&blob),
            Err(StorageError::CollectedOutput { output }) if output == blob.output()
        ));
    }
    #[test]
    fn sibling_slots_inherit_retention_and_share_blob_lifetime() {
        let snapshot = snapshot(62);
        let lineage = lineage(snapshot, "same-unit", 1);
        let storage = IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(0));
        let bytes = b"equal canonical payload".to_vec();
        let owner = RetainOwner::new("captured-execution");

        let first = storage
            .seal_canonical_instance(
                SealCanonicalOutputInput {
                    slot: storage.allocate::<(u64, String)>(allocation(snapshot, "same-unit")),
                    lineage: lineage.clone(),
                    side_tables: IrSideTables::default(),
                    payload: (101, "equal canonical payload".to_owned()),
                    canonical_bytes: bytes.clone(),
                    decode: BlobDecoder::new(|bytes| {
                        Ok((
                            101,
                            String::from_utf8(bytes.to_vec()).expect("valid fixture bytes"),
                        ))
                    }),
                },
                true,
            )
            .expect("first physical instance seals");
        storage
            .retain(first.output(), owner.clone())
            .expect("first instance is retained");
        let second = storage
            .seal_canonical_instance(
                SealCanonicalOutputInput {
                    slot: storage.allocate::<(u64, String)>(allocation(snapshot, "same-unit")),
                    lineage: lineage.clone(),
                    side_tables: IrSideTables::default(),
                    payload: (202, "equal canonical payload".to_owned()),
                    canonical_bytes: bytes,
                    decode: BlobDecoder::new(|bytes| {
                        Ok((
                            202,
                            String::from_utf8(bytes.to_vec()).expect("valid fixture bytes"),
                        ))
                    }),
                },
                true,
            )
            .expect("sibling instance inherits retention");

        assert_eq!(first.output(), second.output());
        assert_ne!(first.any().slot, second.any().slot);
        let first_value = storage.get(&first).expect("first reader stays bound");
        let second_value = storage.get(&second).expect("second reader stays bound");
        assert_eq!(&*first_value, &(101, "equal canonical payload".to_owned()));
        assert_eq!(&*second_value, &(202, "equal canonical payload".to_owned()));

        let retained = storage.collect(CollectInput {
            snapshot,
            protected_outputs: Vec::new(),
        });
        assert_eq!(retained.outputs_dropped, 0);
        assert_eq!(retained.retained_outputs, 2);
        assert!(
            storage
                .release(first.output(), &owner)
                .expect("owner releases")
        );
        assert!(!storage.release(first.output(), &owner).unwrap());
        let protected = storage.collect(CollectInput {
            snapshot,
            protected_outputs: vec![first.output()],
        });
        assert_eq!(protected.outputs_dropped, 0);
        assert_eq!(protected.protected_outputs, 2);
        assert!(Arc::ptr_eq(&first_value, &storage.get(&first).unwrap()));
        assert!(Arc::ptr_eq(&second_value, &storage.get(&second).unwrap()));

        storage
            .retain(second.output(), owner.clone())
            .expect("surviving sibling can be retained independently");
        {
            let mut state = storage.state.lock().expect("storage mutex is not poisoned");
            state
                .slots
                .get_mut(&first.any().slot)
                .expect("first slot remains until collection")
                .retain_owners
                .remove(&owner);
        }
        let sibling_collection = storage.collect(CollectInput {
            snapshot,
            protected_outputs: Vec::new(),
        });
        assert_eq!(sibling_collection.outputs_dropped, 1);
        assert_eq!(sibling_collection.retained_outputs, 1);
        assert_eq!(sibling_collection.blobs_dropped, 0);
        assert_eq!(Arc::strong_count(&first_value), 1);
        assert!(matches!(
            storage.get(&first),
            Err(StorageError::CollectedOutput { .. })
        ));
        assert_eq!(
            &*storage
                .get(&second)
                .expect("retained sibling and blob survive"),
            &(202, "equal canonical payload".to_owned())
        );

        let third = storage
            .seal_canonical_instance(
                SealCanonicalOutputInput {
                    slot: storage.allocate::<(u64, String)>(allocation(snapshot, "same-unit")),
                    lineage,
                    side_tables: IrSideTables::default(),
                    payload: (303, "equal canonical payload".to_owned()),
                    canonical_bytes: b"equal canonical payload".to_vec(),
                    decode: BlobDecoder::new(|bytes| {
                        Ok((
                            303,
                            String::from_utf8(bytes.to_vec()).expect("valid fixture bytes"),
                        ))
                    }),
                },
                true,
            )
            .expect("new sibling inherits the surviving owner's retention");
        assert_ne!(second.any().slot, third.any().slot);
        assert!(third.any().generation().get() > second.any().generation().get());
        assert!(matches!(
            storage.get(&first),
            Err(StorageError::CollectedOutput { .. })
        ));
        assert_eq!(
            &*storage
                .get(&second)
                .expect("older reader survives new generation"),
            &(202, "equal canonical payload".to_owned())
        );
        assert_eq!(
            &*storage.get(&third).expect("third reader stays bound"),
            &(303, "equal canonical payload".to_owned())
        );

        assert!(
            storage
                .release(second.output(), &owner)
                .expect("owner releases all siblings")
        );
        let final_collection = storage.collect(CollectInput {
            snapshot,
            protected_outputs: Vec::new(),
        });
        assert_eq!(final_collection.outputs_dropped, 2);
        assert_eq!(final_collection.blobs_dropped, 1);
        assert!(matches!(
            storage.get(&second),
            Err(StorageError::CollectedOutput { .. })
        ));
        assert!(matches!(
            storage.get(&third),
            Err(StorageError::CollectedOutput { .. })
        ));
    }

    mod perf_c02 {
        use super::*;

        fn seal_bytes(
            storage: &IrStorageService,
            snapshot: BuildSnapshotId,
            name: &str,
            seed: u8,
            bytes: &[u8],
        ) -> PhaseOutputRef<Vec<u8>> {
            storage
                .seal_blob(SealBlobOutputInput {
                    slot: storage.allocate(allocation(snapshot, name)),
                    lineage: lineage(snapshot, name, seed),
                    side_tables: IrSideTables::default(),
                    canonical_bytes: bytes.to_vec(),
                    decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
                })
                .unwrap()
        }

        fn backing(
            storage: &IrStorageService,
            handle: &PhaseOutputRef<Vec<u8>>,
        ) -> Arc<BlobBacking> {
            let StoragePlacement::Blob { blob, .. } = handle.placement() else {
                panic!("fixture must use canonical blob placement");
            };
            storage.state.lock().unwrap().blobs[blob].clone()
        }

        #[test]
        fn budgets_preserve_handles_and_bound_storage_owned_bytes() {
            let policy = StoragePolicy::with_blob_spill_threshold(0);
            let baseline = IrStorageService::with_policy(policy.clone());
            let snapshot = snapshot(90);
            let payloads: &[&[u8]] = &[b"ab", b"cd", b"oversized canonical payload"];
            let expected = payloads
                .iter()
                .enumerate()
                .map(|(index, bytes)| {
                    seal_bytes(
                        &baseline,
                        snapshot,
                        &format!("budget-{index}"),
                        index as u8,
                        bytes,
                    )
                })
                .collect::<Vec<_>>();
            for (encoded, decoded) in [(0, 0), (3, 3), (usize::MAX, usize::MAX)] {
                let storage =
                    IrStorageService::with_memory_budgets(policy.clone(), encoded, decoded);
                let mut callers = Vec::new();
                for (index, bytes) in payloads.iter().enumerate() {
                    let handle = seal_bytes(
                        &storage,
                        snapshot,
                        &format!("budget-{index}"),
                        index as u8,
                        bytes,
                    );
                    assert_eq!(handle.any(), expected[index].any());
                    assert_eq!(
                        handle.any().storage_fingerprint(),
                        expected[index].any().storage_fingerprint()
                    );
                    callers.push(storage.get(&handle).unwrap());
                    assert_eq!(callers.last().unwrap().as_slice(), *bytes);
                    assert_eq!(
                        Arc::strong_count(callers.last().unwrap()),
                        if bytes.len() <= decoded { 2 } else { 1 }
                    );
                    if index == 1 && decoded == 3 {
                        assert_eq!(
                            Arc::strong_count(&callers[0]),
                            1,
                            "byte budget evicts the older decoded value"
                        );
                    }
                    assert!(storage.encoded_bytes.load(Ordering::Relaxed) <= encoded);
                    assert!(storage.state.lock().unwrap().decoded_bytes <= decoded);
                    if bytes.len() > encoded {
                        let owner = backing(&storage, &handle);
                        let BlobBacking::File { path, .. } = owner.as_ref() else {
                            panic!("oversized encoded payload must be readable from disk");
                        };
                        assert_eq!(std::fs::read(path).unwrap().as_slice(), *bytes);
                    }
                }
                storage.collect(CollectInput {
                    snapshot,
                    protected_outputs: Vec::new(),
                });
                assert_eq!(storage.encoded_bytes.load(Ordering::Relaxed), 0);
                assert_eq!(storage.state.lock().unwrap().decoded_bytes, 0);
                for (caller, bytes) in callers.iter().zip(payloads) {
                    assert_eq!(caller.as_slice(), *bytes);
                }
            }
        }

        #[test]
        fn disk_blob_lifetime_spans_snapshots_siblings_and_read_owners() {
            let storage = IrStorageService::with_memory_budgets(
                StoragePolicy::with_blob_spill_threshold(0),
                0,
                32,
            );
            let first_snapshot = snapshot(91);
            let other_snapshot = snapshot(92);
            let first = seal_bytes(&storage, first_snapshot, "shared", 91, b"shared bytes");
            let sibling = storage
                .seal_canonical_instance(
                    SealCanonicalOutputInput {
                        slot: storage.allocate(allocation(first_snapshot, "shared")),
                        lineage: lineage(first_snapshot, "shared", 91),
                        side_tables: IrSideTables::default(),
                        payload: b"shared bytes".to_vec(),
                        canonical_bytes: b"shared bytes".to_vec(),
                        decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
                    },
                    true,
                )
                .unwrap();
            let other = seal_bytes(&storage, other_snapshot, "other", 92, b"shared bytes");
            assert_ne!(first.any().slot, sibling.any().slot);
            let read_owner = backing(&storage, &first);
            assert!(Arc::ptr_eq(&read_owner, &backing(&storage, &other)));
            let BlobBacking::File { path, .. } = read_owner.as_ref() else {
                panic!("disk backing");
            };
            let path = path.clone();
            let caller = storage.get(&first).unwrap();
            let owner = RetainOwner::new("budget-lifetime");
            storage.retain(first.output(), owner.clone()).unwrap();
            assert_eq!(
                storage
                    .collect(CollectInput {
                        snapshot: first_snapshot,
                        protected_outputs: Vec::new(),
                    })
                    .retained_outputs,
                2
            );
            assert_eq!(Arc::strong_count(&caller), 2);
            storage.release(first.output(), &owner).unwrap();
            assert_eq!(Arc::strong_count(&caller), 1);
            assert_eq!(storage.state.lock().unwrap().decoded_bytes, 0);
            assert_eq!(
                storage
                    .collect(CollectInput {
                        snapshot: first_snapshot,
                        protected_outputs: vec![first.output()],
                    })
                    .protected_outputs,
                2
            );
            assert_eq!(
                storage
                    .collect(CollectInput {
                        snapshot: other_snapshot,
                        protected_outputs: Vec::new(),
                    })
                    .blobs_dropped,
                0
            );
            assert!(path.exists());
            assert_eq!(storage.get(&sibling).unwrap().as_slice(), b"shared bytes");
            let last = storage.collect(CollectInput {
                snapshot: first_snapshot,
                protected_outputs: Vec::new(),
            });
            assert_eq!(last.outputs_dropped, 2);
            assert_eq!(last.blobs_dropped, 1);
            assert!(path.exists(), "captured backing owner retains the file");
            drop(read_owner);
            assert!(!path.exists(), "last backing owner removes the file");
            assert_eq!(caller.as_slice(), b"shared bytes");
            assert_eq!(
                storage.collect(CollectInput {
                    snapshot: first_snapshot,
                    protected_outputs: Vec::new(),
                }),
                CollectionSummary::default()
            );
            assert!(matches!(
                storage.get(&first),
                Err(StorageError::CollectedOutput { .. })
            ));
        }

        #[test]
        fn corrupt_and_missing_disk_bytes_never_reach_decoder() {
            for missing in [false, true] {
                let storage = IrStorageService::with_memory_budgets(
                    StoragePolicy::with_blob_spill_threshold(0),
                    0,
                    0,
                );
                let snapshot = snapshot(93);
                let calls = Arc::new(AtomicUsize::new(0));
                let observed = calls.clone();
                let handle = storage
                    .seal_blob(SealBlobOutputInput {
                        slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "corrupt")),
                        lineage: lineage(snapshot, "corrupt", 93),
                        side_tables: IrSideTables::default(),
                        canonical_bytes: b"original".to_vec(),
                        decode: BlobDecoder::new(move |bytes| {
                            observed.fetch_add(1, Ordering::SeqCst);
                            Ok(bytes.to_vec())
                        }),
                    })
                    .unwrap();
                let owner = backing(&storage, &handle);
                let BlobBacking::File { path, .. } = owner.as_ref() else {
                    panic!("disk backing");
                };
                if missing {
                    std::fs::remove_file(path).unwrap();
                } else {
                    std::fs::write(path, b"tampered").unwrap();
                }
                for _ in 0..2 {
                    assert!(
                        matches!(storage.get(&handle), Err(StorageError::CorruptBlob { output }) if output == handle.output())
                    );
                }
                assert_eq!(calls.load(Ordering::SeqCst), 0);
                assert_eq!(storage.state.lock().unwrap().decoded_bytes, 0);
            }
        }

        #[test]
        fn failed_disk_spill_publishes_nothing_and_leaves_no_temporary_file() {
            struct RestoreDirectory(Option<std::path::PathBuf>, std::path::PathBuf);
            impl Drop for RestoreDirectory {
                fn drop(&mut self) {
                    SPILL_DIRECTORY.with(|directory| {
                        directory.replace(self.0.take());
                    });
                    std::fs::remove_dir_all(&self.1).unwrap();
                }
            }
            let directory = std::env::temp_dir().join(format!(
                "mizar-spill-failure-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            std::fs::create_dir(&directory).unwrap();
            let blocked = directory.join("not-a-directory");
            std::fs::write(&blocked, b"block file creation").unwrap();
            let previous = SPILL_DIRECTORY.with(|value| value.replace(Some(blocked)));
            let _restore = RestoreDirectory(previous, directory.clone());
            let storage = IrStorageService::with_memory_budgets(
                StoragePolicy::with_blob_spill_threshold(0),
                0,
                0,
            );
            let snapshot = snapshot(96);
            let lineage = lineage(snapshot, "failed-spill", 96);
            let output = lineage.output;
            let slot = storage.allocate::<Vec<u8>>(allocation(snapshot, "failed-spill"));
            assert!(matches!(
                storage.seal_blob(SealBlobOutputInput {
                    slot,
                    lineage,
                    side_tables: IrSideTables::default(),
                    canonical_bytes: b"cannot spill".to_vec(),
                    decode: BlobDecoder::new(|bytes| Ok(bytes.to_vec())),
                }),
                Err(StorageError::BlobWrite { .. })
            ));
            assert!(matches!(
                storage.retain(output, RetainOwner::new("no-publication")),
                Err(StorageError::UnknownOutput { .. })
            ));
            assert!(storage.state.lock().unwrap().blobs.is_empty());
            assert_eq!(storage.encoded_bytes.load(Ordering::Relaxed), 0);
            assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
            storage.collect(CollectInput {
                snapshot,
                protected_outputs: Vec::new(),
            });
        }

        #[test]
        fn collected_payload_and_decoder_destructors_can_reenter_storage() {
            struct Reenter(std::sync::Weak<IrStorageService>, Arc<AtomicUsize>);
            impl Drop for Reenter {
                fn drop(&mut self) {
                    let storage = self.0.upgrade().unwrap();
                    assert!(
                        storage.state.try_lock().is_ok(),
                        "destruction must release storage lock"
                    );
                    storage.collect(CollectInput {
                        snapshot: snapshot(199),
                        protected_outputs: Vec::new(),
                    });
                    self.1.fetch_add(1, Ordering::SeqCst);
                }
            }
            let storage = Arc::new(IrStorageService::with_memory_budgets(
                StoragePolicy::with_blob_spill_threshold(0),
                0,
                0,
            ));
            let snapshot = snapshot(94);
            let drops = Arc::new(AtomicUsize::new(0));
            let mut held = None;
            for (index, name) in ["collected", "caller-held"].iter().enumerate() {
                let handle = storage
                    .seal(SealOutputInput {
                        slot: storage.allocate(allocation(snapshot, name)),
                        lineage: lineage(snapshot, name, index as u8),
                        side_tables: IrSideTables::default(),
                        payload: Reenter(Arc::downgrade(&storage), drops.clone()),
                    })
                    .unwrap();
                if index == 1 {
                    held = Some(storage.get(&handle).unwrap());
                }
            }
            let capture = Reenter(Arc::downgrade(&storage), drops.clone());
            let _blob = storage
                .seal_blob(SealBlobOutputInput {
                    slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "decoder")),
                    lineage: lineage(snapshot, "decoder", 94),
                    side_tables: IrSideTables::default(),
                    canonical_bytes: b"decoder bytes".to_vec(),
                    decode: BlobDecoder::new(move |bytes| {
                        let _capture = &capture;
                        Ok(bytes.to_vec())
                    }),
                })
                .unwrap();
            assert_eq!(
                storage
                    .collect(CollectInput {
                        snapshot,
                        protected_outputs: Vec::new()
                    })
                    .outputs_dropped,
                3
            );
            assert_eq!(drops.load(Ordering::SeqCst), 2);
            drop(held);
            assert_eq!(drops.load(Ordering::SeqCst), 3);
        }

        #[test]
        fn disk_decode_racing_collection_keeps_read_owner_without_resurrection() {
            let storage = IrStorageService::with_memory_budgets(
                StoragePolicy::with_blob_spill_threshold(0),
                0,
                32,
            );
            let snapshot = snapshot(95);
            let barrier = Arc::new(Barrier::new(2));
            let decoder_barrier = barrier.clone();
            let handle = storage
                .seal_blob(SealBlobOutputInput {
                    slot: storage.allocate::<Vec<u8>>(allocation(snapshot, "disk-race")),
                    lineage: lineage(snapshot, "disk-race", 95),
                    side_tables: IrSideTables::default(),
                    canonical_bytes: b"in-flight disk bytes".to_vec(),
                    decode: BlobDecoder::new(move |bytes| {
                        decoder_barrier.wait();
                        decoder_barrier.wait();
                        Ok(bytes.to_vec())
                    }),
                })
                .unwrap();
            let path = match backing(&storage, &handle).as_ref() {
                BlobBacking::File { path, .. } => path.clone(),
                _ => panic!("disk backing"),
            };
            std::thread::scope(|scope| {
                let read = scope.spawn(|| storage.get(&handle));
                barrier.wait();
                assert_eq!(
                    storage
                        .collect(CollectInput {
                            snapshot,
                            protected_outputs: Vec::new()
                        })
                        .blobs_dropped,
                    1
                );
                assert!(path.exists(), "in-flight reader retains backing file");
                barrier.wait();
                let caller = read.join().unwrap().unwrap();
                assert_eq!(caller.as_slice(), b"in-flight disk bytes");
                assert!(!path.exists());
                assert!(storage.state.lock().unwrap().decoded.is_empty());
                assert!(matches!(
                    storage.get(&handle),
                    Err(StorageError::CollectedOutput { .. })
                ));
            });
        }
    }
}
