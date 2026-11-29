//! PgLens application layer.
//!
//! Use cases orchestrate domain logic through port traits. This crate must
//! compile without SQLx, Axum, or Tauri imports so that every delivery shell
//! exercises identical behaviour.

pub mod ports;
pub mod use_cases;

pub use ports::CatalogPort;
pub use use_cases::{Probe, ProbeResult};
