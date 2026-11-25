use super::*;

// Allocate at the original first-field position; all stage validation remains at the caller.
pub(super) fn publish_native_output<T: Send + Sync + 'static>(
    publisher: &mizar_ir::publisher::PhaseOutputPublisher,
    snapshot: mizar_session::BuildSnapshotId,
    identity: (IrPipelinePhase, IrWorkUnit, OutputKind),
    input: impl FnOnce(
        mizar_ir::storage::PendingOutputSlot<T>,
        IrPipelinePhase,
        IrWorkUnit,
        OutputKind,
    ) -> PublishOutputInput<T>,
) -> Result<mizar_ir::storage::PhaseOutputRef<T>, mizar_ir::publisher::PublishError> {
    let (phase, work_unit, output_kind) = identity;
    let slot = publisher.allocate(
        snapshot,
        phase.clone(),
        work_unit.clone(),
        output_kind.clone(),
        SchemaVersion::new(1),
    );
    publisher.publish(input(slot, phase, work_unit, output_kind))
}

// Retention is bound to one authenticated process-local frame, not a portable decoder.
pub(super) fn retained_native_decoder<T: Clone + Send + Sync + 'static>(
    bytes: &[u8],
    payload: &T,
) -> BlobDecoder<T> {
    let expected = bytes.to_vec();
    let retained = payload.clone();
    BlobDecoder::new(move |bytes| {
        if bytes != expected {
            return Err(BlobDecodeError::new("native retained storage bytes differ"));
        }
        Ok(retained.clone())
    })
}

macro_rules! record_storage_producer_call {
    () => {
        #[cfg(test)]
        super::framing::record_storage_producer_call();
    };
}
pub(super) use record_storage_producer_call;

pub(super) fn native_source_storage_framing(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    domain: &[u8],
) -> Option<Vec<u8>> {
    let syntax = ast.canonical_bytes()?;
    framing::encode(
        domain,
        &[
            module.package().as_str().as_bytes(),
            module.path().as_str().as_bytes(),
            syntax.as_slice(),
        ],
        32 * 1024 * 1024,
    )
}
