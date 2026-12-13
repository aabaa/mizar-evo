//! Stable external artifact projections and publication support.
//!
//! This crate owns the published artifact boundary described by
//! [`00.crate_plan.md`]. Schema and store modules land through task-scoped
//! changes so that each behavior keeps its own spec and tests.
//!
//! [`00.crate_plan.md`]: ../../../../doc/design/mizar-artifact/en/00.crate_plan.md

/// Canonical artifact serialization, schema-version checks, and hash framing.
pub mod store;

/// Published module-summary schema and validating reader/writer.
pub mod module_summary;

/// Published registration-summary schema and validating reader/writer.
pub mod registration_summary;

/// Published proof-witness reference schema and validating reader/writer.
pub mod proof_witness;

/// Published verified-artifact schema and validating reader/writer.
pub mod verified_artifact;

/// Portable source-comment envelopes and structural validation.
pub mod comment_projection;

/// In-memory original-syntax direct citation projection; no serialized schema.
pub mod direct_by;

/// Published package manifest schema and transaction manager.
pub mod manifest;

/// Published claim-closure audit schema and manifest transport.
pub mod claim;
