//! Core library for local-first RTL auditing.
//!
//! Parsing, analysis, formal-property generation, and driver generation will
//! share one source-located RTL intermediate representation.

/// Version of the RTL auditor package.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
