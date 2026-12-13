//! Proof policy, selection, status projection, and witness-publication boundary.
//!
//! `mizar-proof` owns policy decisions between untrusted evidence producers and
//! trusted kernel validation results. It records, selects, projects, and stages
//! proof evidence, but it does not accept proofs.
//!
//! Trusted acceptance comes only from `mizar-kernel` `KernelCheckResult`
//! values whose status is accepted and whose evidence check kind is a proof
//! obligation. Backend proof methods, resolution traces, SMT proof objects,
//! backend logs, externally attested records, diagnostics, accepted
//! consistency checks, and cache records are not promoted into trusted proof status
//! or trusted `used_axioms`.

#![forbid(unsafe_code)]

pub mod claim;
pub mod policy;
pub mod selection;
pub mod status;
pub mod witness_store;
