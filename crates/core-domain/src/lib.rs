//! PgLens domain layer.
//!
//! This crate has no I/O dependencies. It owns the stable error taxonomy and
//! the canonical wire representation of result values, so every adapter and
//! transport agrees on the same shapes.

pub mod error;
pub mod value;

pub use error::{DomainError, ErrorCode};
pub use value::{Cell, ColumnMeta};
