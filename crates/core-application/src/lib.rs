//! Application layer.
//!
//! Use cases depend on port traits, not on SQLx, Axum, or Tauri. Both delivery
//! shells call into the same code.

pub mod ports;
pub mod use_cases;

pub use ports::CatalogPort;
pub use use_cases::{Probe, ProbeResult};
