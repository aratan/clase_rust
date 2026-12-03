//! Core library for local-first RTL auditing.
//!
//! Parsing, analysis, formal-property generation, and driver generation share
//! a source-located RTL representation. The parser adapter currently exposes
//! module declarations while keeping the concrete syntax tree available for
//! subsequent IR lowering.

pub mod rtl;

/// Version of the RTL auditor package.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
